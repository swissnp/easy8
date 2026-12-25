from pathlib import Path
from zipfile import ZipFile
import pefile, re,hashlib
out=Path(__file__).parent
z=ZipFile(next((Path.home()/'Downloads').glob('EN-NetSDK(Windows64)*.zip')))
print('ZIP error',z.testzip())
seen=set()
for f in z.namelist():
 n=f.rsplit('/',1)[-1]
 if re.search(r'p2p|\.pdb$',n,re.I):print('Package',n)
 if n.lower().endswith(('.h','.cpp','.java','.cs','.txt')):
  t=z.read(f).decode('utf8','ignore')
  for line in t.splitlines():
   if re.search(r'NETMODE_P2P|P2PInit|P2PLogin|P2PLogon|P2PClient|P2PConnect|P2P SDK|p2p mode|g_iNetMode = NETMODE_TCP',line,re.I) and line not in seen:
    seen.add(line);print('source',n,line[:155])
 if not n.lower().endswith('.dll'):continue
 b=z.read(f);h=hashlib.sha256(b).hexdigest()
 if h in seen:continue
 seen.add(h)
 p=pefile.PE(data=b,fast_load=True)
 p.parse_data_directories(directories=[0,1])
 exports={s.name.decode('ascii','ignore'):s.address for s in getattr(getattr(p,'DIRECTORY_ENTRY_EXPORT',None),'symbols',[]) if s.name}
 keys=[k for k in exports if re.search('p2p|stun|holepunch|nat_traversal|peerconnect',k,re.I)]
 print(n,len(exports),keys[:8])
 if any('NetClient_StartRecv_V5' in k for k in exports):
  print(f,h,hex(p.OPTIONAL_HEADER.ImageBase),[(k,hex(v)) for k,v in exports.items() if 'NetClient_StartRecv_V' in k])
  print('imports',[x.dll.decode() for x in p.DIRECTORY_ENTRY_IMPORT])
  (out/'sdk.dll').write_bytes(b)
