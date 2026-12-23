"""Give each changed file back the line endings it has in HEAD (editors on Windows write CRLF).

Before a commit: python tools/line-endings.py $(git diff --name-only)
"""
import subprocess, difflib, sys
for f in sys.argv[1:]:
    head = subprocess.run(['git','show','HEAD:'+f],capture_output=True).stdout.decode('utf-8').splitlines(keepends=True)
    now = open(f,'rb').read().decode('utf-8').splitlines(keepends=True)
    hs=[l.rstrip('\r\n') for l in head]; ns=[l.rstrip('\r\n') for l in now]
    out=[]
    sm=difflib.SequenceMatcher(None,hs,ns,autojunk=False)
    for op,i1,i2,j1,j2 in sm.get_opcodes():
        if op=='equal':
            out.extend(head[i1:i2])
        else:
            out.extend(now[j1:j2])
    open(f,'wb').write(''.join(out).encode('utf-8'))
