// Decompile functions at the given vaddrs (hex, without image base). Args: <out.c> <vaddr>...
// @category Phoenix
import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;

import java.io.PrintWriter;

public class Decompile extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        DecompInterface decompiler = new DecompInterface();
        decompiler.openProgram(currentProgram);
        try (PrintWriter out = new PrintWriter(args[0])) {
            for (int i = 1; i < args.length; i++) {
                Address at = currentProgram.getImageBase().add(Long.parseLong(args[i], 16));
                disassemble(at);
                Function f = getFunctionAt(at);
                if (f == null) {
                    f = createFunction(at, null);
                }
                if (f == null) {
                    out.println("// " + args[i] + ": no function");
                    continue;
                }
                DecompileResults r = decompiler.decompileFunction(f, 120, monitor);
                out.println("// ===== " + args[i] + " " + f.getName(true));
                out.println(r.decompileCompleted()
                        ? r.getDecompiledFunction().getC()
                        : "// failed: " + r.getErrorMessage());
            }
        }
        decompiler.dispose();
    }
}
