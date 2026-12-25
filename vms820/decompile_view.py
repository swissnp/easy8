import logging,angr
logging.disable(logging.WARNING)
p=angr.Project('libP2PSDK_V3.dylib',auto_load_libs=False)
cfg=p.analyses.CFGFast(regions=[(0x8916c,0x8ace0)],function_starts=[0x8916c],normalize=True,resolve_indirect_jumps=False,data_references=False)
fn=cfg.kb.functions[0x8916c]
print(fn.name,len(list(fn.blocks)),flush=True)
d=p.analyses.Decompiler(fn,cfg=cfg.model)
if d.codegen: open('StartPlay.c.txt','w').write(d.codegen.text)
