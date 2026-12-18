"""Live integration test: requires the compose container listening on localhost."""
import os
import selectors
import subprocess
import time

OPTIONS=[
    "ssh","-T","-p","2222","-o","StrictHostKeyChecking=no",
    "-o","UserKnownHostsFile=/dev/null","-o","PreferredAuthentications=none",
    "-o","BatchMode=yes","visitor@127.0.0.1"
]
players=[]
selector=selectors.DefaultSelector()
data={}

def connect():
    p=subprocess.Popen(OPTIONS,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL)
    players.append(p)
    data[p]=bytearray()
    selector.register(p.stdout,selectors.EVENT_READ,p)
    return p

def wait_for(markers, targets, timeout=18):
    deadline=time.monotonic()+timeout
    while not all(all(mark in data[p] for mark in markers) for p in targets):
        remaining=deadline-time.monotonic()
        if remaining<=0:
            raise AssertionError({p.pid:bytes(data[p][-2400:]) for p in targets})
        for key,_ in selector.select(min(remaining,0.5)):
            p=key.data
            chunk=os.read(key.fileobj.fileno(),8192)
            if not chunk:
                selector.unregister(key.fileobj)
                if p in targets:
                    raise AssertionError(f"Session {p.pid} ended before expected frame")
            else:
                data[p].extend(chunk)
                if len(data[p])>200000:
                    del data[p][:-100000]

try:
    a=connect()
    wait_for([b"ACCESS VERIFICATION"],[a])
    b=connect()
    wait_for([b"A new challenger has arrived",b"YOUR PIT",b"CHALLENGER PIT"],[a,b])
    wait_for([b"DUEL ACTIVE // SCORE x2",b"ADH-D-DoS"],[a,b])
    b.stdin.write(b"q\n"); b.stdin.flush()
    b.wait(timeout=8)
    # Clear old frames before checking the remaining player transitions to solo.
    data[a].clear()
    wait_for([b"BLOCK TARPIT / ACCESS VERIFICATION"],[a])
    a.stdin.write(b"q\n"); a.stdin.flush()
    a.wait(timeout=8)
    print("PASS: two SSH sessions match, pause, render both pits, resume, and unpair")
finally:
    selector.close()
    for p in players:
        if p.poll() is None:
            p.terminate()
            try: p.wait(timeout=3)
            except subprocess.TimeoutExpired:
                p.kill(); p.wait()
