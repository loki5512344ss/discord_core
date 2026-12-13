# Discord voice transport: an implementation guide for the TUI

This document was prepared through static analysis on 2026-12-12, without network access, launching applications, executing JS, or reading user data. It is a design guide, not verified compatibility with the current server. The text describes audio reception and transmission; `discord_core` does not yet implement voice.

## Sources and confidence

Every table and paragraph below has a source label; the label applies to all claims in that block. **“Documentation (from memory)” does not mean that the page was opened or its currency checked today.** Links are provided for future verification, not as a report of online research.

- **[D] Documentation (from memory):** [official voice description](https://docs.discord.com/developers/topics/voice-connections), [opcodes and close codes](https://docs.discord.com/developers/topics/opcodes-and-status-codes), [user voice](https://docs.discord.food/topics/voice-connections), [Gateway](https://docs.discord.food/topics/gateway), [DAVE](https://daveprotocol.com/), RFC 3550 (RTP), RFC 6716 (Opus), RFC 9420 (MLS). Exact current versions, dates when E2EE becomes mandatory, and new close codes require another check.
- **[P] Phoenix: strings/path:** `phoenix-audit/re/functions.tsv` is an address and Rust source path map; `phoenix-audit/phx.strings` contains strings. These establish the presence of names/components, not source code or a traffic dump. Addresses below are the first TSV column, in hexadecimal.
- **[W] Web:** local files in `discord-research/web/modules/`. This permitted sample did not identify a factory that reveals the full voice handshake. The index lists `ChannelRTCStore` (628983), `SpeakingStore` (485296), and `VoiceStateStore` (977997), but this **does not confirm the UDP or voice WebSocket format**. Transport factories previously excluded in their entirety were neither recovered nor executed. Numbers refer to bundle `web.7313b47fcaa51471`.
- **[E] Electron:** `discord-research/electron/docs/native-modules.md`, sections “Confirmed addons” and “Unknown and missing”; a secondary local report with references to JS modules. This is a source about the shell, not the native engine ABI.
- **[A] Assumption / design decision:** recommended architecture, effort estimates, and unconfirmed current details. These items must not be implemented as a proven server contract.

## 1. Overall connection flow

**[D]** The main Gateway and voice Gateway are separate connections with separate sessions and heartbeats. For a guild channel, the main Gateway receives a Voice State Update command, opcode **4**, with `guild_id`, `channel_id`, `self_mute`, and `self_deaf`. To leave, use `channel_id=null`. The client's own `VOICE_STATE_UPDATE` (with `user_id`, `session_id`, and channel) and `VOICE_SERVER_UPDATE` (with `guild_id`, `endpoint`, and `token`) are required. They may arrive in either order; voice identify must not start until a matching pair for the current join attempt is available. `endpoint=null` means waiting for server allocation. The voice server token is a separate short-lived secret, not the account token.

**[D]** A direct/group call uses a private `channel_id`, while `guild_id` in the main Voice State Update is absent or null depending on the user Gateway schema. In voice identify, `server_id` is the private channel ID, not an invented guild ID. User events `CALL_CREATE`, `CALL_UPDATE`, and `CALL_DELETE` describe the call; REST `POST /channels/{channel_id}/call/ring` with `recipients` rings participants and does not replace the media server connection. The exact current DM-call creation/resumption order and nullable REST fields are not confirmed here; verify them separately before implementation rather than copying the guild scenario with `guild_id=channel_id`.

**[D]** After receiving the endpoint, the client opens a voice TLS WebSocket, completes Identify/Ready, discovers its external UDP IP/port, selects transport and encryption, receives Session Description, and starts the media stream. A voice server/token change requires negotiating a new connection; data from two join attempts must not be mixed. The main Gateway stays connected throughout the call.

```text
main Gateway: op 4 -> VOICE_STATE_UPDATE + VOICE_SERVER_UPDATE
                                      |
voice WebSocket: Identify -> Hello / Ready -> Select Protocol -> Session Description
                                      |                              |
UDP:                          IP discovery                   RTP + AEAD
                                                             Opus / DAVE
```

**[A]** Useful TUI states are `Disconnected -> Joining -> ConnectingWs -> DiscoveringUdp -> Negotiating -> Connected -> Reconnecting`. Each attempt receives a generation; late events from an earlier connection are discarded. Wait timeouts and a cancel button are essential for usability; specific durations are a client decision.

## 2. Voice Gateway

**[D]** The URL is built from the supplied endpoint: `wss://<endpoint>/?v=8`. This is the **voice** version, not the main Gateway's `v=10`. Historical implementations used v4/v7; heartbeat and resume structures depend on the version. Do not hardcode the endpoint. The guide below uses v8; if the current server version differs, recheck the contract.

| op | Name and direction | Main fields / purpose |
|---:|---|---|
| 0 | Identify, client → server | `server_id`, `user_id`, `session_id`, `token`; identifiers are strings. The supported DAVE version (`max_dave_protocol_version`) is also advertised if required by the current contract |
| 1 | Select Protocol, client → server | `protocol:"udp"`, `data:{address,port,mode}` after discovery; codecs may be negotiated |
| 2 | Ready, server → client | `ssrc`, `ip`, `port`, `modes`; this is the **UDP** server address |
| 3 | Heartbeat, client → server | In v8, an object `d:{t:<nonce/time>,seq_ack:<last received sequence>}`; do not use the scalar heartbeat of older versions here |
| 4 | Session Description, server → client | `mode`, `secret_key` (transport key bytes), selected codecs/DAVE version according to the negotiated schema |
| 5 | Speaking, both directions | `speaking` (bitmask), `delay`, `ssrc`; from the server, also `user_id` to map the source |
| 6 | Heartbeat ACK, server → client | Acknowledges the heartbeat nonce/time; the format depends on the version |
| 7 | Resume, client → server | `server_id`, `session_id`, `token`, and in v8 `seq_ack` to replay missed events |
| 8 | Hello, server → client | `heartbeat_interval` in milliseconds |
| 9 | Resumed, server → client | Successful voice WS resumption |
| 11 | Clients Connect, server → client | Connected users; do not treat this as a replacement for Speaking SSRC mapping |
| 12 | Video, stream control | Briefly outside the scope of audio |
| 13 | Client Disconnect, server → client | `user_id`; remove the user's SSRC mapping/decoders |
| 14 | Session Update | Updates negotiated parameters; do not confuse this with the main session |
| 15–16 | Historical service extensions | Not needed for the initial audio transport; exact current contracts have not been established |
| 17 | Channel Options Update | Additional channel parameters; the exact current schema has not been established |
| 21–31 | DAVE | See section 5 |

Source for the entire table: **[D] documentation (from memory)**. The table does not claim to be a complete registry of all new extensions.

**[D]** Send Identify when the WS opens; handle Hello and Ready independently, without assuming a single arrival order. Start heartbeat using **Hello.heartbeat_interval**, not Ready. The server interval is an upper bound; a client policy of `min(interval, 5000 ms)` has been seen for v8, but its currency needs checking. Missing ACKs must trigger reconnect rather than allow endless sending. Save the voice event sequence (v8 `seq`) for `seq_ack`, separately from the main Gateway sequence. Deadlines must use a monotonic clock; network operations must not block heartbeat.

**[D]** Ready → UDP discovery → Select Protocol → Session Description. Before sending audio, announce Speaking and associate RTP with the client's own SSRC. An ordinary WS reconnect with a still-valid media session permits Resume; an invalid session requires a new Identify/full negotiation. Do not unconditionally reuse the key, SSRC, and UDP socket after a full session restart.

| Close code | Meaning from memory | Client action (design) |
|---:|---|---|
| 4001 / 4002 | Unknown opcode / decoding error | Fix the format; do not retry indefinitely |
| 4003 / 4005 | Not authenticated / already authenticated | Check the state order |
| 4004 | Authentication failure | Obtain new parameters through the main Gateway |
| 4006 / 4009 | Invalid session / session timeout | Full reconnection |
| 4011 | Server not found | Refresh voice server data |
| 4012 | Unknown protocol | Check Select Protocol and versions |
| 4014 | Individual client disconnected | Wait/check the main voice state; do not loop resume |
| 4015 | Voice server crashed | Attempt resume after a delay, then join again |
| 4016 | Unknown encryption mode | Select the intersection of Ready.modes and the implementation |
| 4017 | E2EE/DAVE required | Implement a supported version; do not bypass the requirement |

Sources: meanings **[D] documentation (from memory)**, action column **[A] design decision**. Code 4017 and any newer codes particularly need a current check; an unsupported code must terminate/restart the connection with bounded retries rather than be treated as success.

## 3. UDP, RTP, and transport encryption

**[D]** Discovery v4+ sends **74 bytes**, in network byte order: `type:u16=1`, `length:u16=70`, `ssrc:u32`, then 66 zero bytes. The response has the same format: `type=2`, `length=70`, SSRC, 64 bytes of NUL-terminated ASCII address, and `port:u16` in the last two bytes. Validate length, type, SSRC, valid address/port, and sender. Do not confuse this with historical 70-byte discovery without type/length. Select Protocol contains the external address/port **from the response**, not the local bind address.

**[D]** The basic audio RTP header is 12 bytes: byte 0 `0x80` (v2 without extensions/CSRC), byte 1 usually `0x78` (payload type 120, no marker), sequence u16, timestamp u32, SSRC u32, all big-endian. At 48 kHz and 20 ms, sequence increases by 1 per RTP packet and timestamp by 960 samples **per channel**, regardless of stereo. Counters wrap at their bit width. Incoming packets may have CSRC, RTP extension, and padding; always stripping the first 12 bytes and decoding the rest is invalid. Parse the header and lengths before passing payload to the decoder; distinguish RTCP/other datagrams from audio.

| Mode | Nonce and format | Selection status |
|---|---|---|
| `aead_aes256_gcm_rtpsize` | 32-bit counter suffix, zero-padded to a 12-byte AES-GCM nonce | Preferred when present in Ready and hardware AES support is available |
| `aead_xchacha20_poly1305_rtpsize` | 32-bit counter suffix, zero-padded to a 24-byte XChaCha20 nonce | Modern option required for compatibility according to documentation from memory |
| `xsalsa20_poly1305` | Nonce = RTP header, zero-padded to 24 bytes | Historical; do not base a new implementation on it |
| `xsalsa20_poly1305_suffix` | Random 24-byte nonce at the end | Historical |
| `xsalsa20_poly1305_lite` | 4-byte counter at the end, nonce padded to 24 bytes | Historical; **not** AEAD rtpsize |

Table source: **[D] documentation (from memory)**. **[P] Phoenix: strings** contain both `aead_aes256_gcm_rtpsize` and `aead_xchacha20_poly1305_rtpsize` (`phx.strings:783937`); this confirms the names but not the cryptographic packet layout.

**[D]** Modern packet: `cleartext RTP header || AEAD ciphertext || authentication tag (16 bytes) || counter suffix (4 bytes)`. The cleartext header portion serves as AAD. For rtpsize with the X-bit, the 4-byte RTP extension preamble is also included; the extension data itself is encrypted. CSRC entries increase the header size. Verify the exact AAD calculation for extensions against test vectors before implementation; the simplification “AAD is always 12 bytes” is incompatible with extensions. `secret_key` from Session Description is 32 bytes for these modes. The suffix is copied to the beginning of the nonce, with the remaining bytes zero; counter byte order and tag placement should be established using external vectors for the selected mode, as they are not confirmed by local traffic here.

**[A]** Do not reuse a nonce with the same key; renew the media session/key before exhausting the 32-bit counter. Check the tag before decoding, bound sizes, maintain a replay protection window, and correctly distinguish RTP sequence wraparound. Do not log keys or the voice token. A separate synthetic UDP harness should test truncation, invalid tags, replay, reordering, extensions, and IPv4/IPv6 discovery. These source materials do not justify claiming that the cryptography has already been verified.

**[D]** DAVE adds inner E2EE media encryption **before** outer transport AEAD. Reception reverses the order: transport authentication/decryption → media payload parsing → DAVE decrypt → Opus decode. The voice server still routes RTP by SSRC, but the transport key does not give it DAVE media keys.

## 4. Audio pipeline

**[D]** The typical voice codec is Opus, with an RTP clock of 48 000 Hz and stereo support. A practical initial configuration is 20 ms, 960 samples/channel (1920 interleaved samples for stereo), one Opus packet per RTP packet. Opus also supports other durations; sample counts and bytes must not be confused. Bitrate depends on quality/channel/conditions; 64 kbit/s is a reasonable starting configuration for speech, not a mandatory Discord constant. DTX reduces transmission during silence; FEC helps with loss but increases buffering and bitrate requirements.

**[A]** Transmission: device callback → bounded ring buffer → resampler/channel conversion → VAD or PTT → Opus encoder → DAVE frame encryption → RTP → transport AEAD → UDP. The callback must not wait for the network, take long-lived locks, or allocate memory per sample. Sending follows monotonic pacing; a lagging stream drops stale frames rather than sending a second of accumulated audio in a burst. For the first version, PTT is simpler than robust VAD and echo cancellation.

**[D]** Speaking op 5 is a bitmask: microphone=1, soundshare=2, priority=4. For an ordinary microphone, send `speaking:1, delay:0, ssrc:<own>` before the first packets. When speech ends, send several Opus silence frames (the historical recommendation is five with payload `F8 FF FE`), then Speaking=0; verify the exact DTX/E2EE session behavior during implementation. Speaking describes the source state and does not replace actual RTP packets.

**[A]** Reception: separate `user ↔ SSRC` mappings, jitter buffer, Opus decoder, and DAVE decryptor/context per sender. An initial adaptive jitter target of 40–80 ms is a client choice, not a protocol requirement. The buffer orders sequence/timestamp, discards late/duplicate packets, and outputs PLC on loss; if the next packet is available, Opus in-band FEC is possible with a one-frame delay. Results are aligned to a common PCM clock, mixed in float with gain/limiter, and then passed to the playback ring buffer. One Opus decoder cannot serve different speakers: its state belongs to a stream. Clock drift requires resampling, otherwise the buffer will gradually overflow/empty.

**[P] Phoenix: strings/path.** `phx.strings:5815` contains a check for `opus_custom_mode_create(48000, 960, NULL)`; `:17636` contains `libopus 1.6.1`; `:17525` contains `media_engine/components/audio/playback-audio/src/opus.rs`; build paths lead to `media_engine/sys/opus/opus-sys/vendor/opus/`. This confirms the presence of Opus and the corresponding size in the binary but does not prove that every call uses stereo/20 ms. Jitter/concealment strings likewise do not reveal the jitter buffer algorithm.

## 5. E2EE DAVE and MLS

**[D]** DAVE means Discord Audio & Video End-to-End Encryption. MLS manages group membership and key epochs; media frames are encrypted by the separate DAVE protocol using keys derived from MLS. Simply encrypting each RTP payload with an arbitrary MLS exporter is invalid: DAVE has its own framing, counters, codec-aware cleartext regions, derivation/ratchet, and version transitions. The server coordinates public material exchange and routing but must not receive the final media keys.

**[D]** Support is advertised through `max_dave_protocol_version`; the selected version is tied to Session Description and transitions. Historically, version 0 indicated no DAVE. When the server requires E2EE, a client without the corresponding implementation cannot join the call. The enforcement schedule has changed and may differ for DM/group/guild and special channels; **the exact active date/matrix as of 2026-12-12 has not been established here**. Do not promise that plaintext fallback is still permitted.

| op | Message | Purpose / direction |
|---:|---|---|
| 21 | DAVE Prepare Transition | Server supplies `transition_id` and target `protocol_version` |
| 22 | DAVE Execute Transition | Server activates the prepared transition |
| 23 | DAVE Transition Ready | Client confirms readiness for the transition |
| 24 | DAVE Prepare Epoch | Server supplies the next epoch/version |
| 25 | DAVE MLS External Sender | Server → client: external sender material |
| 26 | DAVE MLS Key Package | Client → server: MLS KeyPackage |
| 27 | DAVE MLS Proposals | Server → client: group change proposals |
| 28 | DAVE MLS Commit Welcome | Client → server: commit and welcome |
| 29 | DAVE MLS Announce Commit Transition | Server → client: commit linked to a transition |
| 30 | DAVE MLS Welcome | Server → joining client: welcome |
| 31 | DAVE MLS Invalid Commit Welcome | Client → server: rejected commit/welcome |

Table source: **[D] documentation (from memory)**. 21–24 are JSON control messages; MLS 25–30 use binary frames, while 31 is control JSON according to memory. Server binary frames in v8 use a u16 sequence prefix, then a u8 opcode and op-specific bytes; client frames have a u8 opcode without the server sequence prefix. Internal transition ID/list fields and Commit+Welcome serialization must come from a specific specification/libdave version; **this table does not replace a binary wire schema**.

**[D]** When creating/joining a group, a participant creates a KeyPackage; it receives an external sender and Welcome, or processes Proposals/Commit in an existing group. Membership changes advance the MLS epoch and refresh sender keys. Prepare Transition prepares new contexts; the client reports Ready only after successfully installing the keys. Execute Transition switches transmission; for late frames, reception may temporarily retain the previous context within the specification's limits. Prepare Epoch differs from Execute Transition: the MLS epoch number and transition ID are distinct entities. Commit/welcome errors require protocol-defined recovery/a new KeyPackage rather than continuing with old keys.

**[P] Phoenix: strings/path.** Present are `voice/src/call/dave_group.rs` (`phx.strings:11349`), messages `consecutive invalid DAVE commit/welcome messages` (`:9679`), `refused DAVE protocol downgrade to version 0` (`:13083`), `DAVE message rejected for protocol version` (`:13946`), and `invalid DAVE message` (`:16398`). They confirm error/transition handling in this build, but not the exact MLS ciphersuite or global server enforcement of DAVE. Code at these paths was not decompiled.

**[D]** The open reference library is [discord/libdave](https://github.com/discord/libdave), C++ (check the license and API of the selected release locally/later). Known names in the Rust ecosystem include `davey` and `dave`/libdave bindings; the completeness of specific crates, versions, compatibility, and licenses were not checked in this work. These are names for future searches, not a verified dependency list. OpenMLS and mls-rs implement MLS but **do not implement Discord DAVE by themselves**. A Rust implementation needs DAVE media framing, version negotiation, exporter/ratchets, and known cross-implementation vectors.

**[A]** The least risky route for a first version is to isolate libdave behind a narrow safe Rust wrapper or select a verified compatible Rust implementation after an audit. Compatibility tests should determine the choice, rather than merely having MLS in the dependency list. Test join/leave/rejoin, multiple speakers, epoch changes mid-stream, invalid commits, late frames, downgrade, and key cleanup on leaving. E2EE support cannot be claimed without these checks.

## 6. Video and screen sharing: out of scope

**[D]** Video uses additional SSRC/RTX, codecs (such as VP8/H264), stream descriptions, RTCP feedback, and bitrate adaptation. Screen sharing adds screen capture and sometimes a separate Go Live connection/session and soundshare. DAVE covers media frames, but framing depends on the codec. The audio Opus packetizer cannot be applied to video without a separate implementation.

**[P] Phoenix: path.** `voice/src/call/video.rs`, `voice/src/call/go_live.rs`, and `ops-voice/src/capture_picker.rs` appear in strings/TSV. This is only an observation of components present. Video capture, video codecs, and sharing are outside the scope of this TUI.

## 7. What needs to be added to the TUI

**[A]** Proposed separation: `dc-voice` owns WS/UDP/RTP/AEAD/DAVE and participant events; the audio backend owns capture/playback and devices; the TUI only sends join/leave/mute/PTT and displays state. The main Gateway must provide typed voice state/server events and be able to send op 4; the current `Event::Unknown` and ordinary chat API are insufficient. Neither the account token nor voice session secrets should reach UI state/snapshots.

| Stage | Work and evidence of the result | Estimate for an experienced Rust developer |
|---|---|---|
| 1 | Typed main voice events, join/leave, attempt generations; synthetic Gateway | 1–3 days |
| 2 | Voice WS v8, heartbeat/ACK, resume/close codes; loopback WS fixtures | 3–5 days |
| 3 | UDP discovery, RTP/RTCP parsing, two AEAD modes; independent vectors and negative packets | 3–6 days |
| 4 | Opus encoder/decoder, jitter/PLC/FEC/mixer; offline PCM roundtrip with loss | 4–8 days |
| 5 | DAVE wrapper/compatibility/epochs; known vectors and multi-party harness | 5–15 days with a suitable library; a custom implementation takes significantly longer |
| 6 | Capture/playback, device selection, resampling, and PTT; local audio loopback | 3–7 days |
| 7 | TUI integration, recovery/soak, testing a real authorized call as a separate stage | 3–7 days |

Source for the entire table: **[A] assumption / estimate**, not a promised deadline. Roughly 4–10 working weeks in total with a compatibility margin; without a current specification and E2EE vectors, the scope is uncertain.

**[D]** `cpal` is a portable Rust API for devices and callback audio I/O; on Linux, the specific backend depends on the build. PipeWire can be used directly through Rust bindings or through a compatible ALSA/PulseAudio layer. Having PipeWire on the system does not mean that every cpal build uses it natively. Opus options include libopus through `opus`/`audiopus`/sys bindings; the completeness of pure Rust codecs needs separate checking. This information comes from memory of the ecosystem; package availability was not checked here.

**[A]** For NixOS, pin device/libopus dependencies in the project devShell; do not change the system toolchain for an example. Start with 48 kHz stereo and PTT; if the device runs at 44.1 kHz, add a resampler. Device switching, suspend/resume, a missing microphone, and backpressure need separate tests. Audio callbacks should communicate with Tokio through bounded nonblocking queues, not through `.await`.

## 8. Web, Electron, and Phoenix: known and unknown

| Client | What can be stated | What the source does not prove |
|---|---|---|
| Web | **[D] documentation (from memory):** the browser path typically uses WebRTC (ICE/SDP/DTLS-SRTP); ordinary JS has no raw UDP access. **[W] web: module index** lists RTC/voice stores 628983, 485296, 977997 | The local sample does not establish a specific transport factory, SDP, or DAVE transform. WebRTC/SRTP is not equivalent to the raw UDP AEAD in section 3 |
| Electron | **[E]** `discord_voice` is among the premap targets, `mainScreenPreload.js`, module 30820; the `.node` itself is absent from the examined tree | Premap does not mean an installed/successfully loaded addon. Methods, ABI, and the internal audio pipeline are unknown |
| Phoenix | **[P]** TSV contains `voice/src/call/driver.rs` (for example `e3b563f`, line 720; `e3c5e64`, line 400), `voice/src/latest.rs` (`e46c226`, line 256), `ops-voice/src/guild_rooms.rs` (`e342f38`, line 293), `ops-voice/src/stage.rs` (`e3b3310`, line 260). Strings: `voice/src/call/gateway.rs:14763`, `ops-voice/src/voice_connect.rs:19739`, `ops-voice/src/oop_media.rs:12103` | Source paths are panic/debug references, not recovered function bodies or proof of the full network flow |
| Phoenix media | **[P]** `phx.strings:571788` contains `libdiscord_media_core.so` and `oop-media: media engine library loaded` / `unusable`; `crates/media/src/loader.rs` appears in TSV (`cb56cb9`, line 752) | `crates/media` includes content loading/viewing and cannot be classified entirely as a voice engine. The `.so` string does not establish an ABI, execution path, or successful loading in a live client |

**[A]** Portable parts are the call model, state management, codecs, and negotiated protocol. Device access and browser transport differ. For the first native TUI version, implementing the documented UDP path and DAVE through an open library is appropriate; attempting to load private `libdiscord_media_core.so` without an ABI and licensing is unnecessary.

## Readiness criteria for the future implementation

**[A]** This document is sufficient for decomposition and building a synthetic harness but does not replace checking the current DAVE binary schema and cryptographic vectors. Before claiming compatibility, confirm the negotiated voice version/heartbeat, exact AAD/nonce for RTP extensions, binary MLS messages, current E2EE requirements, and DM-call startup. Then test bidirectional audio roundtrip and multiple speakers, loss/reordering, epoch changes, reconnect/leave, devices, and the absence of secrets in diagnostics. No live call was made in this task.
