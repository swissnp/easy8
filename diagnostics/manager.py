"""One-shot directory and callback test. Never tries a proxy or relay login."""
import ipaddress
import pathlib
import re
import subprocess as sp
import sys
import threading
import time
import os

ROOT = pathlib.Path('/run/tiandy-check')
BINDIR = '/opt/tiandy-test'
EVENT = re.compile(r'(FINAL_STATUS|DIRECTORY_ROLE|CONTROL_READY|SDK_EVENT|SDK_PHASE|DIRECTORY_ONLINE|CALLBACK_AUTHENTICATED|DIRECTORY_COUNT|DIRECTORY_LOOKUP|ASSIGNMENT|PROXY_RESULT|Login status|Login error|Stream rejected|Reported mode|Channel 1 substream bytes|Capture result)([0-9 :,-]*(?: channel [0-9]+ stream [0-9]+)?)')

def metrics(source):
    out=sp.check_output(['ss','-Hnti','state','established'],text=True,timeout=3)
    snapshot={}
    for line in out.replace('\n\t',' ').splitlines():
        parts=line.split()
        if len(parts)<4 or parts[2].split(':')[-1] not in ('6400','6401'):continue
        who='NVR' if parts[3].rsplit(':',1)[0] in (source,'[::ffff:'+source+']') else 'client'
        nums=dict(re.findall(r'(bytes_sent|bytes_received|bytes_acked):(\d+)',line))
        snapshot[who+':'+parts[2].split(':')[-1]]=tuple(int(nums.get(k,0)) for k in ('bytes_sent','bytes_received','bytes_acked'))
    return snapshot

def sockets(source):
    data=sp.check_output(['ss','-Hnt','state','established'],text=True,timeout=3)
    return {line.split()[2].rsplit(':',1)[-1] for line in data.splitlines()
            if len(line.split())>=4 and line.split()[3].rsplit(':',1)[0] in (source,'[::ffff:'+source+']')}

def can_request_video(authenticated, connected):
    return authenticated and '6401' in connected

def run(address):
    wan=str(ipaddress.IPv4Address(address))
    source=str(ipaddress.IPv4Address((ROOT/'ip').read_text().strip()))
    device=(ROOT/'id').read_bytes().strip()
    creds=sys.stdin.buffer.read(1024).splitlines()
    if not re.fullmatch(rb'[A-Za-z0-9_-]{1,31}',device) or len(creds)!=4 or any(not 0<len(k)<=15 for k in creds):
        raise ValueError('Invalid account input')
    events={k:threading.Event() for k in ('DIRECTORY_ONLINE','CALLBACK_AUTHENTICATED')}
    units=[]
    def consume(p,port):
        for line in p.stdout:
            m=EVENT.search(line.decode(errors='ignore'))
            if m:
                print(port,m[0],flush=True)
                if m[1] in events: events[m[1]].set()
    def start(port,payload):
        unit='tiandy-test-%d-%d'%(os.getpid(),port)
        args=['systemd-run','--quiet','--pipe','--wait','--collect','--unit='+unit,'-E','LD_LIBRARY_PATH='+BINDIR+'/lib']
        for rule in ['DynamicUser=yes','ProtectSystem=strict','PrivateTmp=yes','NoNewPrivileges=yes','MemoryMax=145M','WorkingDirectory='+BINDIR,'RuntimeMaxSec=145','IPAddressDeny=any','IPAddressAllow='+source+'/32','IPAddressAllow=localhost','IPAddressAllow='+wan+'/32']:
            args+=['-p',rule]
        if '--baseline' in sys.argv: args+=['-E','BASELINE=1']
        args += [BINDIR+'/diagnostics/receiver',wan,str(port)]
        if port==6400:args.append('--registration-only')
        p=sp.Popen(args,stdin=sp.PIPE,stdout=sp.PIPE,stderr=sp.STDOUT)
        t=threading.Thread(target=consume,args=(p,port),daemon=True)
        units.append((unit,p,t))
        t.start()
        p.stdin.write(b'\n'.join(payload)+b'\n')
        p.stdin.flush()
        return p
    def wait_for(p,event,seconds):
        deadline=time.monotonic()+seconds
        while time.monotonic()<deadline and p.poll() is None:
            if events[event].wait(.25):return True
        return False
    try:
        directory=start(6400,[device])
        if not wait_for(directory,'DIRECTORY_ONLINE',70):return 5
        previous=metrics(source)
        print("Before client",previous,flush=True)
        if '--baseline' in sys.argv:
            directory.stdin.write(b'\n'.join(creds[:2])+b'\n')
            directory.stdin.flush()
            viewer=directory
        else:
            viewer=start(6401,[device]+creds[:2]+[wan.encode()]+creds[2:])
        deadline=time.monotonic()+60
        observed=set()
        while viewer.poll() is None and time.monotonic()<deadline:
            observed.update(sockets(source))
            latest=metrics(source)
            if previous!=latest:
                print("Changed",latest,flush=True)
                previous=latest
            if events['CALLBACK_AUTHENTICATED'].wait(.4):break
        print('Observed recorder ports',sorted(observed))
        auth=events['CALLBACK_AUTHENTICATED'].is_set()
        connected=sockets(source)
        print('Recorder sockets',sorted(connected),'viewer exit',viewer.poll(),flush=True)
        if '--baseline' in sys.argv:
            print("Control login",auth)
            return 0 if auth else 11
        if not can_request_video(auth,connected):
            print('No verified callback. No video requested.')
            return 14
        print("Verified callback login, no video requested")
        sp.run(['systemctl','stop',units[0][0]],timeout=8,check=True)
        time.sleep(6)
        remaining=sockets(source)
        print("After directory stop",sorted(remaining),flush=True)
        result=viewer.wait(timeout=16)
        if '6400' in remaining or '6401' not in remaining:return 19
        return result
    finally:
        for unit,p,t in reversed(units):
            if p.poll() is None:
                sp.run(['systemctl','stop',unit],timeout=12,stderr=sp.DEVNULL)
            t.join(2)
if __name__=='__main__':
    sys.exit(run(sys.argv[1]))
