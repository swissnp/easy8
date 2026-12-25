import angr,logging
logging.disable(logging.CRITICAL)
for lib,groups in [('libp2pv3client',[(0xd080,0xd648,'Stream'),(0xd938,0xdb18,'RelayCallback')]),('libP2PSDK_V3',[(0x8cd28,0x8d09c,'ByHole'),(0x8d09c,0x8d4b4,'ByProxy')])]:
 for start,end,label in groups:
  p=angr.Project(lib+'.dylib',auto_load_libs=False)
  cfg=p.analyses.CFGFast(regions=[(start,end)],function_starts=[start],normalize=True,resolve_indirect_jumps=False,data_references=False)
  d=p.analyses.Decompiler(cfg.kb.functions[start],cfg=cfg.model)
  if d.codegen:open(label+'.c.txt','w').write(d.codegen.text)
