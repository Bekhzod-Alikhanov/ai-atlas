import csv,json,sys
sys.stdout.reconfigure(encoding='utf-8')
rows=list(csv.DictReader(open(sys.argv[1],encoding='utf-8'),delimiter=';'))
P=['policy_capacity','ai_infrastructure','governance','public_sector_adoption','development_diffusion','resilience']; W=[.10,.30,.10,.10,.25,.15]; G=[[0,2,3],[1,4],[5]]
pol={}
for r in rows:
    v=[float(r[p]) for p in P]; pol[r['name']]=[sum(W[k]*v[k] for k in g)/sum(W[k] for k in g) for g in G]
def score(n,w): return sum(a*b for a,b in zip(pol[n],w))
def rank(n,w): s=score(n,w); return 1+sum(score(m,w)>s for m in pol if m!=n)
d=json.load(open(sys.argv[2],encoding='utf-8'))
mix=[[.3,.55,.15],[.4,.5,.1],[1/3]*3,[1,0,0],[0,1,0],[0,0,1]]; bad=0
for name,vals in d['mixes']:
    exp=[rank(name,w) for w in mix]; bad+=exp!=vals; print(name,vals,'ok' if exp==vals else exp)
# crossing table: independent check by stepping just before and after each crossing
o=[.3,.55,.15]
for who,to,tab in d['walks']:
    at=lambda t:[a+(b-a)*t for a,b in zip(o,to)]
    ts=[]
    for m in pol:
        if m==who: continue
        a=score(m,o)-score(who,o); b=score(m,to)-score(who,to)
        if (a>0)!=(b>0): ts.append((a/(a-b),m))
    ts.sort(); exp=[]
    for t,m in ts: exp.append([rank(who,at(min(1,t+1e-9))),m])
    got=[[r[0],r[1]] for r in tab]; bad+=got!=exp; print('walk',who,len(got),'rows','ok' if got==exp else 'MISMATCH')
print('live ranks',[(x,'ok' if rank(x[0],x[1])==x[2] else rank(x[0],x[1])) for x in d['live']])
bad+=sum(rank(x[0],x[1])!=x[2] for x in d['live']); print('BAD',bad)
