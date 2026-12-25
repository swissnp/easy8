import pefile,capstone as cs,bisect,re
from pathlib import Path
out=Path(__file__).parent
p=pefile.PE(str(out/'sdk.dll'),fast_load=True)
p.parse_data_directories(directories=[0,3])
base=p.OPTIONAL_HEADER.ImageBase
mem=p.get_memory_mapped_image()
fn={s.struct.BeginAddress:s.struct.EndAddress for s in p.DIRECTORY_ENTRY_EXCEPTION}
begin=sorted(fn)
def owner(rva):return begin[bisect.bisect_right(begin,rva)-1]
md=cs.Cs(cs.CS_ARCH_X86,cs.CS_MODE_64)
def asm(a):
 return list(md.disasm_lite(mem[a:fn[a]],a))
def dump(a,pat='.'):
 for loc,size,op,args in asm(a):
  if re.search(pat,op+' '+args): print(hex(loc),op,args)
if __name__=='__main__':
 for m in re.finditer(b'StartRecvVideo\x00',mem):
  print(hex(m.start()),mem[m.start()-32:m.end()])
 for m in re.finditer(rb'\x48\x8d[\x05\x0d\x15\x1d\x25\x2d\x35\x3d]|\x4c\x8d[\x05\x0d\x15\x1d\x25\x2d\x35\x3d]',mem):
  i=m.start()
  a=i+7+int.from_bytes(mem[i+3:i+7],'little',signed=True)
  if mem[a:a+26]==b'CLS_Server::StartRecvVideo':print(hex(owner(i)),hex(i))
