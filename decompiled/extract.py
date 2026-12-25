from pathlib import Path
import hashlib,logging
logging.basicConfig(level=logging.ERROR)
import angr
out=Path(__file__).resolve().parent
lib=out.parent/'lib/libnvssdk.so'
assert hashlib.sha256(lib.read_bytes()).hexdigest()=='8861f7b4c607de95443e0399fd5917c986815f31670a7c4db825939d11a72611'
p=angr.Project(str(lib),auto_load_libs=False)
base=p.loader.main_object.mapped_base
targets=[('StartRecvVideo',0x32753a,0x9b4),('V5',0x31a61a,0xb3),('V4',0x31a0af,0x109),('Inner_StartRecvEx',0x31a1b8,0x462),('Inner_StartRecv',0x319da9,0x306),('ServerList_StartRecv',0x381010,0x180),('Server_StartRecv',0x325cee,0x66c)]
regions=[(base+a,base+a+n) for _,a,n in targets]
cfg=p.analyses.CFGFast(regions=regions,normalize=True,force_complete_scan=False,start_at_entry=False,symbols=False,function_prologues=False,function_starts=[a for a,b in regions])
for name,a,n in targets:
    f=cfg.kb.functions[base+a]
    print(name,hex(a),len(list(f.blocks)),flush=True)
    dec=p.analyses.Decompiler(f,cfg=cfg.model)
    if dec.codegen:
        (out/(name+'.c.txt')).write_text(f'// SDK 5.5.0.0 Linux x64, ELF VA {a:#x}. angr {angr.__version__}. Inferred pseudocode only.\n'+dec.codegen.text)
