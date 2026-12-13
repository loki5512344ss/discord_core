// Create and name functions from functions.tsv, grouped into namespaces by source file.
// Args: <functions.tsv> <path prefix filter>
// @category Phoenix
import ghidra.app.script.GhidraScript;
import ghidra.app.util.NamespaceUtils;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.program.model.symbol.Namespace;
import ghidra.program.model.symbol.SourceType;

import java.io.BufferedReader;
import java.nio.file.Files;
import java.nio.file.Path;

public class ApplyPaths extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        String prefix = args[1];
        int done = 0, failed = 0;
        try (BufferedReader reader = Files.newBufferedReader(Path.of(args[0]))) {
            String row;
            while ((row = reader.readLine()) != null && !monitor.isCancelled()) {
                String[] c = row.split("\t");
                if (!c[2].startsWith(prefix)) {
                    continue;
                }
                Address at = currentProgram.getImageBase().add(Long.parseLong(c[0], 16));
                try {
                    disassemble(at);
                    Function f = getFunctionAt(at);
                    if (f == null) {
                        f = createFunction(at, null);
                    }
                    if (f == null) {
                        failed++;
                        continue;
                    }
                    String module = c[2].substring(prefix.length())
                            .replaceAll("\\.rs$", "")
                            .replace("/src/", "/")
                            .replaceAll("[^A-Za-z0-9_/]", "_")
                            .replace("/", "::");
                    Namespace ns = NamespaceUtils.createNamespaceHierarchy(
                            module, null, currentProgram, SourceType.USER_DEFINED);
                    f.setParentNamespace(ns);
                    f.setName("L" + c[3] + "_" + c[0], SourceType.USER_DEFINED);
                    f.setComment(c[2] + ":" + c[3] + "\nrefs: " + c[4]);
                    done++;
                    if (done % 500 == 0) {
                        println("named " + done);
                    }
                } catch (Exception e) {
                    failed++;
                }
            }
        }
        println("DONE named=" + done + " failed=" + failed);
    }
}
