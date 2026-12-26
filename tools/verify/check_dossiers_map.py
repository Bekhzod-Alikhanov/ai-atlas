# The numbers of the dossier that the first check did not touch: extremes over the map, shares, plans in words, passed countries.
import sys,re,subprocess,unicodedata
sys.path.insert(0,sys.argv[0].rsplit('/',1)[0]); sys.stdout.reconfigure(encoding='utf-8')
import goal as G, map as M
from concurrent.futures import ProcessPoolExecutor
slug=lambda n:'terraces-'+re.sub('-+','-',''.join(c if c.isalnum() else '-' for c in unicodedata.normalize('NFD',n.lower()) if not unicodedata.combining(c))).strip('-')+'-2026.pdf'
PIL=['Policy capacity','AI infrastructure','Governance','Public sector adoption','Development & diffusion','Resilience']
def text(f,*a): return subprocess.run(['pdftotext',*a,'-enc','UTF-8',f,'-'],capture_output=True,check=True).stdout.decode()
def one(n):
    i=M.N.index(n); f=f'{sys.argv[1]}/{slug(n)}'; err=[]; k=0; t1=text(f,'-table','-l','1'); raw=re.sub(r'\s+',' ',text(f,'-raw'))
    big=re.search(r'Worst on the map\s*\n\s*(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s*\n',re.sub(r'\n\s*\n','\n',t1)); lo,hi=M.extremes(i)
    if not big: err.append('no row of extremes')
    else:
        got=[int(x) for x in big.groups()]; lo=min(lo,*got[1:4]); k+=2
        if got[4:]!=[lo,hi]: err.append(('extremes',got,lo,hi))
    x=G.v[n]; lost=[w*(100-a) for w,a in zip(G.W,x)]; m=re.search(r'Largest loss: (.+?), ([\d.]+) of the ([\d.]+) points',raw); k+=2
    if not m or abs(lost[PIL.index(m[1])]-max(lost))>1e-9 or abs(float(m[2])-max(lost))>.0051 or abs(float(m[3])-sum(lost))>.0051: err.append(('loss',m and m.groups()))
    if n=='United States':
        m=re.search(r'it is number (\d+)',raw); k+=1
        if not m or int(m[1])!=hi: err.append(('first',m and m[0],hi))
        return n,k,err
    to=re.search(r'Way to a goal: (.+?) \1 is',raw)[1]; q=M.pole(G.v[to])
    say=re.search(r'points ahead\. It stands higher on (.+?)\.(?= Pillar)',raw); k+=1; w=M.word(M.share(q-M.pole(x)))
    if not say or say[1]!=w: err.append(('before',say and say[1],w))
    for way,head,stop in (('short','Shortest way Add','Even way Add'),('even','Even way Add','Passed on the way')):
        p=G.plan(n,to,way); s=raw[raw.index(head):]; s=s[:s.index(stop)]; k+=4
        m=re.search(r'Add ([\d.]+) points in (\d) pillars?',s); r=int(re.search(r'Arrives at (\d+)',s)[1])
        cnt=sum(a-b>5e-4 for a,b in zip(p,x))
        if abs(float(m[1])-sum(p)+sum(x))>.0501 or int(m[2])!=cnt: err.append((way,m[0],sum(p)-sum(x),cnt))
        if r!=G.rank(p,n): err.append((way,'rank',r,G.rank(p,n)))
        w=M.word(M.share(q-M.pole(p))); m=re.search(r'With other weights (.+?)\.(?: |$)',s)
        if (w is None)!=(m is None or 'leads on' not in m[1]) or w and not m[1].endswith(w): err.append((way,'after',m and m[0],w))
        if way=='even':
            m=re.search(r'(\d+)% of every gap',s); g=[(b-a) for a,b in zip(x,G.v[to])]; q2=[(p[j]-x[j])/g[j] for j in range(6) if g[j]>1e-9]
            q3=min(1,sorted(q2)[len(q2)//2]); more='>' in s[m.start()-1:m.start()] if m else False
            if m and not (.995<=q3<1 if more else abs(int(m[1])/100-q3)<=.0051): err.append(('even share',m[0],q2))
        if way=='short': short=p
    s=raw[raw.index('Passed on the way ')+18:raw.index(' The shortest way on the relief')].rstrip('.'); top=G.s(short)
    want=sorted((G.s(y),m) for m,y in G.v.items() if m!=n and G.s(x)<G.s(y)<=top); want=[m for _,m in want]; k+=len(want)
    m=re.search(r', (\d+) more, ',s)
    if m:
        a,b=s.split(m[0]); a,b=a.split(', '),b.split(', ')
        if a!=want[:len(a)] or b!=want[-len(b):] or len(a)+len(b)+int(m[1])!=len(want): err.append(('passed',s,want))
    elif sorted(s.split(', '))!=sorted(want): err.append(('passed',s,want))
    return n,k,err
if __name__=='__main__':
    names=M.N[int(sys.argv[2]) if len(sys.argv)>2 else 0::int(sys.argv[3]) if len(sys.argv)>3 else 1]
    with ProcessPoolExecutor(6) as ex: res=list(ex.map(one,names,chunksize=4))
    for n,_,e in res:
        if e: print('BAD',n,e[:3])
    print(len(res),'files,',sum(r[1] for r in res),'more numbers, BAD',sum(bool(r[2]) for r in res))
