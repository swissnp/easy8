import os,subprocess as sp,sys,socket,select,threading,ipaddress,re,time,pathlib
P=pathlib.Path(__file__).resolve().parent.parent
VPS='159.223.60.32'
ssh=['ssh','-o','BatchMode=yes','-o','StrictHostKeyChecking=yes','-o','UserKnownHostsFile='+str(P/'known_hosts'),'root@'+VPS]
docker=['docker','--context','colima-bc']
unit='mac-directory-'+str(os.getpid())
name='mac-viewer-'+str(os.getpid())
public,src,dev=sp.check_output(ssh+['echo "${SSH_CONNECTION%% *}"; cat /run/tiandy-check/ip; echo; cat /run/tiandy-check/id'],timeout=35).decode().split()
assert ipaddress.IPv4Address(public).is_global and ipaddress.IPv4Address(src).is_global and re.fullmatch('[A-Za-z0-9_-]{1,31}',dev)
assert src!=public
reg=(P/'private/registration.txt').read_bytes().splitlines()
guest=(P/'private/viewer.txt').read_bytes().splitlines()
assert len(reg)==len(guest)==2
listen=socket.socket()
listen.setsockopt(socket.SOL_SOCKET,socket.SO_REUSEADDR,1)
listen.bind(('0.0.0.0',6401))
listen.listen(3)
listen.settimeout(1)
seen=threading.Event()
def pump(c):
    with c,socket.create_connection(('127.0.0.1',16401),4) as d:
        d.settimeout(None)
        while True:
            active,_,_=select.select([c,d],[],[],20)
            if not active:return
            for sock in active:
                data=sock.recv(65536)
                if not data:return
                (c if sock is d else d).sendall(data)
def local():
    while True:
        try:c,a=listen.accept()
        except socket.timeout:continue
        except OSError:return
        if a[0]!=src:c.close();continue
        seen.set()
        print('RECORDER_TCP_ARRIVED',flush=True)
        threading.Thread(target=pump,args=(c,),daemon=True).start()
threading.Thread(target=local,daemon=True).start()
remote=f'''cd /opt/tiandy-test && systemd-run --quiet --pipe --wait --collect --unit={unit} -p DynamicUser=yes -p ProtectSystem=strict -p PrivateTmp=yes -p NoNewPrivileges=yes -p MemoryMax=145M -p WorkingDirectory=/opt/tiandy-test -p RuntimeMaxSec=140 -p IPAddressDeny=any -p IPAddressAllow={src}/32 -p IPAddressAllow={public}/32 -p IPAddressAllow=localhost -E LD_LIBRARY_PATH=/opt/tiandy-test/lib /opt/tiandy-test/diagnostics/receiver {VPS} 6400 --registration-only < /run/tiandy-check/id'''
ready=threading.Event()
def log(proc):
    for line in proc.stdout:
        msg=re.search(rb'(DIRECTORY_ROLE|DIRECTORY_ONLINE|DIRECTORY_COUNT|DIRECTORY_LOOKUP|PROXY_RESULT|CALLBACK_AUTHENTICATED|FINAL_STATUS|Login status|Login error|SDK_EVENT|SDK_PHASE|ASSIGNMENT)[ 0-9-]*',line)
        if msg:
            print(msg[0].decode(),flush=True)
            if b'DIRECTORY_ONLINE' in msg[0]:ready.set()
try:
    sp.run(docker+['run','-d','--platform','linux/amd64','--rm','--name',name,'--cap-drop','ALL','--security-opt','no-new-privileges','--read-only','--user','65534:65534','--tmpfs','/work:exec,size=150m,mode=1777','-p','127.0.0.1:16401:6401','-w','/work','ubuntu:24.04','sleep','160'],check=True,stdout=sp.DEVNULL)
    with (P/'mac-test/build.tgz').open('rb') as f:sp.run(docker+['exec','-i',name,'tar','xzf','-'],stdin=f,check=True)
    print('LOCAL_CONTAINER_READY',flush=True)
    directory=sp.Popen(ssh+[remote],stdout=sp.PIPE,stderr=sp.STDOUT)
    threading.Thread(target=log,args=(directory,),daemon=True).start()
    if not ready.wait(69):sys.exit('Registration not ready')
    proc=sp.Popen(docker+['exec','-i','-e','LD_LIBRARY_PATH=/work/lib',name,'./mac-test/receiver',public,'6401'],stdin=sp.PIPE,stdout=sp.PIPE,stderr=sp.STDOUT)
    proc.stdin.write(b'\n'.join([dev.encode()]+guest+[VPS.encode()]+reg)+b'\n')
    proc.stdin.close()
    t=threading.Thread(target=log,args=(proc,),daemon=True)
    t.start()
    result=proc.wait(timeout=64)
    t.join(1)
    print('LOCAL_RESULT',result,'TCP_ARRIVED',seen.is_set(),flush=True)
finally:
    listen.close()
    sp.run(docker+['stop','-t','1',name],stdout=sp.DEVNULL)
    sp.run(ssh+[f'systemctl stop {unit} 2>/dev/null || true; ss -lnt "sport = :6400"'])
