// Print image base and a few section addresses to sanity-check address math.
// @category Phoenix
import ghidra.app.script.GhidraScript;
import ghidra.program.model.mem.MemoryBlock;

public class Info extends GhidraScript {
    @Override
    public void run() throws Exception {
        println("imageBase=" + currentProgram.getImageBase());
        for (MemoryBlock b : currentProgram.getMemory().getBlocks()) {
            if (b.getName().equals(".rodata") || b.getName().equals(".text")) {
                println(b.getName() + " start=" + b.getStart() + " end=" + b.getEnd());
            }
        }
    }
}
