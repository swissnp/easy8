import logging,angr
logging.disable(logging.WARNING)
p=angr.Project('libP2PSDK_V3.dylib',auto_load_libs=False)
cfg=p.analyses.CFGFast(regions=[(0x8a218,0x8a428)],function_starts=[0x8a218],normalize=True,resolve_indirect_jumps=False,data_references=False)
fn=cfg.kb.functions[0x8a218]
print(fn.name,len(list(fn.blocks)),flush=True)
d=p.analyses.Decompiler(fn,cfg=cfg.model)
if d.codegen: open('Selection.c.txt','w').write(d.codegen.text)
