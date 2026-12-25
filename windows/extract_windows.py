from inspect_pe import *
import angr,logging,hashlib
logging.getLogger('angr').setLevel(logging.ERROR)
assert hashlib.sha256((out/'sdk.dll').read_bytes()).hexdigest()=='f0e32dc1abf74ed32ec127e1f284d9d4146c595ea65c777ad84898ee13787aa1'
paths=[[0x2f8440,0x2f8170],[0x2f89b0,0x2f8560]]
for v,path in zip([4,5],paths):
 path.extend([0x2f0200,0x2e2b90,0x2e43b0])
 print('V',v, [hex(i) for i in path],flush=True)
 for src,dst in zip(path,path[1:]): assert any(op=='call' and s==hex(dst) for _,_,op,s in asm(src))
a=0x2e43b0
(out/'Windows-mode.asm').write_text(''.join(f'{i:#x}  {op} {args}\n' for i,_,op,args in asm(a) if 0x2e44ff<=i<=0x2e47e1))
proj=angr.Project(str(out/'sdk.dll'),auto_load_libs=False)
t=[('StartRecvVideo',a),('V4',0x2f8440),('V5',0x2f89b0),('ServerList_StartRecv',0x2f0200),('Server_StartRecv',0x2e2b90),('Inner_StartRecv',0x2f8170),('Inner_StartRecvEx',0x2f8560)]
regions=[(base+i,base+fn[i]) for name,i in t]
cfg=proj.analyses.CFGFast(regions=regions,normalize=True,force_complete_scan=False,start_at_entry=False,symbols=False,function_prologues=False,function_starts=[a for a,b in regions])
for name,r in t:
 f=cfg.kb.functions[base+r]
 dec=proj.analyses.Decompiler(f,cfg=cfg.model)
 if dec.codegen:
  (out/('Win_'+name+'.c.txt')).write_text(f'// Windows x64 SDK 5.5.0.0, RVA {r:#x}, inferred pseudocode, angr {angr.__version__}\n'+dec.codegen.text)
  print(name,len(dec.codegen.text),flush=True)
