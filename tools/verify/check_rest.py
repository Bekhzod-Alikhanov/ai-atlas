import json,re,sys
sys.path.insert(0,sys.argv[0].rsplit('/',1)[0]); sys.stdout.reconfigure(encoding='utf-8')
import goal as G, map as M, numpy as np
d=json.load(open(sys.argv[1]+'/rest.new.json',encoding='utf-8')); n=0; bad=[]; near=lambda a,b,t: abs(float(a)-b)<=t
O=np.array([.30,.55,.15]); PIL=['Policy capacity','AI infrastructure','Governance','Public sector adoption','Development & diffusion','Resilience']
order=lambda w,me: 1+int((np.delete(M.Q,me,0)@w>M.Q[me]@w+1e-9).sum())
for name,w,t,total,head in d['weights']:
    i=M.N.index(name); w=np.array(w)/100; k=[float(x) for x in re.findall(r'score ([\d.]+?)(?=[A-Z])',t)]; p=[int(x) for x in re.findall(r'(?:State|Engine|Resilience)[<>]?(\d+)%',t)]; n+=7
    if len(k)!=3 or any(not near(a,b,.0501) for a,b in zip(k,M.Q[i])) or any(not near(a/100,b,.0051) for a,b in zip(p,w)): bad.append(('groups',name,w,k,p,M.Q[i]))
    if not near(re.search(r'[\d.]+$',total)[0],M.Q[i]@w,.0051): bad.append(('sum',name,total,M.Q[i]@w))
for name,w,rows in d['events']:
    i=M.N.index(name); w=np.array(w)/100; v=w-O; q=[(-O[k]/v[k]) for k in range(3) if v[k]<-1e-12]; rim=O+v*min(q) if q else O
    for r in rows:
        j=M.N.index(r[1]); e=M.Q[j]-M.Q[i]; a,b=e@O,e@rim; at=O+(rim-O)*(a/(a-b)); n+=5
        if any(not near(x.rstrip('%'),y*100,.0501) for x,y in zip(r[3:],at)) or (r[2]=='moves ahead')!=(b>0): bad.append(('event',name,r,at*100))
for name,k,v,head in d['next']:
    x=G.v[name][:]; x[k]=max(x[k],v); pub=G.v[name]; f=[p.lower() for p in PIL].index(re.search(r'Rank as (.+?) rises',head)[1].lower()); n+=1
    if x!=pub and f!=k: bad.append(('profile of another pillar',name,PIL[k],head))
    up=sorted(x[f]+(G.s(y)-G.s(x))/G.W[f] for m,y in G.v.items() if m!=name and G.s(y)>=G.s(x)-1e-12); up=[a for a in up if a<=100]; m=re.search(r'Next to pass: (.+?), at ([\d.]+)\.$',head)
    if up and m:
        t=x[f]+(G.s(G.v[m[1]])-G.s(x))/G.W[f]
        if not near(m[2],up[0],.0501) or not near(m[2],t,.0501): bad.append(('next',name,head,up[:2],t))
    elif up or m: bad.append(('next?',name,head,up[:2]))
for name,to,how,chips,rows,total in d['goal']:
    to=to.rsplit(',',1)[0]; x,y=G.v[name],G.v[to]; p=G.plan(name,to,'short')
    if sorted(c[:-len(e)] for c in chips for e in ('near','middle','far') if c.endswith(e))!=sorted(c[0] for c in G.suggest(name)): bad.append(('chips',name,chips,G.suggest(name)))
    n+=len(chips)
    for k,t in enumerate(rows):
        m=re.match(re.escape(PIL[k])+r'([\d.]+)(?: → ([\d.]+))?weight×(\d+)%goal (\d+\.\d)(.*)$',t); g=G.W[k]*(y[k]-x[k]); n+=4
        e=re.match(r'([\d.]+) points (behind|ahead)',m[5]); said=0 if m[5]=='level' else float(e[1])*(1 if e[2]=='behind' else -1)
        if not near(m[1],x[k],.0501) or m[2] and not near(m[2],p[k],.0501) or not m[2] and p[k]-x[k]>.0501 or int(m[3])!=round(G.W[k]*100) or not near(m[4],y[k],.0501) or not near(said,g,.0051): bad.append(('row',name,to,t,x[k],p[k],y[k],g))
for b in bad[:12]: print('BAD',str(b)[:420])
print(n,'numbers, BAD',len(bad))
