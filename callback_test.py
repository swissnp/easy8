import subprocess as sp, pathlib,sys,time,re,ipaddress,threading
path=pathlib.Path('/run/tiandy-check')
source=str(ipaddress.IPv4Address((path/'ip').read_text().strip()))
device=(path/'id').read_bytes().strip()+b'\n'
wan='159.223.60.32'
login=sys.stdin.buffer.read().splitlines()
assert len(login)==4 and login[0]==b'sgpguest' and login[2]==b'sgpview'
def launch(name,port,data,flags):
    args=['systemd-run','--quiet','--pipe','--wait','--collect','--unit='+name,'-E','LD_LIBRARY_PATH=/opt/tiandy-test/lib']
    for rule in ['DynamicUser=yes','ProtectSystem=strict','PrivateTmp=yes','NoNewPrivileges=yes','MemoryMax=145M','WorkingDirectory=/opt/tiandy-test','RuntimeMaxSec=110','IPAddressDeny=any','IPAddressAllow='+source+'/32','IPAddressAllow=localhost','IPAddressAllow='+wan+'/32']:
        args.extend(['-p',rule])
    p=sp.Popen(args+['/opt/tiandy-test/direct',wan,str(port)]+flags,stdin=sp.PIPE,stdout=sp.PIPE,stderr=sp.STDOUT)
    p.stdin.write(data)
    p.stdin.close()
    return p
def report(p):
    for line in p.stdout:
        txt=line.decode(errors='ignore')
        msg=re.search('(DIRECTORY_ONLINE|Login confirmed|Login status|Login error|Stream rejected|Reported mode|Channel 1 substream bytes|Capture result)[a-zA-Z0-9 ,:-]*',txt)
        if msg:
            print(msg[0],flush=True)
            if 'DIRECTORY_ONLINE' in txt:ready.set()
ready=threading.Event()
def start(*args):
    p=launch(*args)
    threading.Thread(target=report,args=(p,),daemon=True).start()
    return p
def sample():
    dump=sp.check_output(['ss','-tnHi','state','established'],text=True)
    for line in dump.replace('\n\t',' ').splitlines():
        parts=line.split()
        if len(parts)<4:continue
        port=parts[2].split(':')[-1]
        if port not in ('6400','6401'):continue
        peer='recorder' if source+':' in parts[3] else 'local'
        count=re.search(r'bytes_received:(\d+)',line)
        if count: stats[(port,peer)]=max(stats.get((port,peer),0),int(count[1]))
stats={}
try:
    d=start('cam-directory',6400,device,['--registration-only'])
    if not ready.wait(55):sys.exit('No directory registration')
    c=start('cam-client',6401,device+b'\n'.join(login[:2]+[wan.encode()]+login[2:])+b'\n',[])
    deadline=time.monotonic()+48
    while c.poll() is None and time.monotonic()<deadline:
        sample();time.sleep(.25)
    print('Client result',c.poll(),'Peak per-socket received bytes',stats)
finally:
    for name in ['cam-client','cam-directory']:
        sp.run(['systemctl','stop',name],stderr=sp.DEVNULL)
