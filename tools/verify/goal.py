import csv,sys,math
sys.stdout.reconfigure(encoding='utf-8')
rows=list(csv.DictReader(open('data/processed/gairi-2026.csv',encoding='utf-8'),delimiter=';'))
P=['policy_capacity','ai_infrastructure','governance','public_sector_adoption','development_diffusion','resilience']; W=[.10,.30,.10,.10,.25,.15]
v={r['name']:[float(r[p]) for p in P] for r in rows}
s=lambda x:sum(a*b for a,b in zip(x,W)); M=0.01
def rank(x,me): o=s(x); return 1+sum(s(y)>o for m,y in v.items() if m!=me)
def suggest(me):
    out=[]
    for lo,hi in ((0,3),(3,8),(8,15)):
        c=[(math.sqrt(sum(w*(a-b)**2 for w,a,b in zip(W,v[me],v[m]))),m) for m in v if m!=me and lo<s(v[m])-s(v[me])<=hi]
        if c: d,m=min(c); out.append((m,round(d,3),round(s(v[m])-s(v[me]),4)))
    return out
def plan(me,to,way):
    a,b=v[me],v[to]; need=s(b)-s(a)+M; x=a[:]; lag=[k for k in range(6) if b[k]>a[k]]
    if way=='short':
        for k in sorted(lag,key=lambda k:(-W[k],-(b[k]-a[k]))):
            d=min(b[k]-a[k],need/W[k]); x[k]+=d; need-=d*W[k]
    else:
        A=sum(W[k]*(b[k]-a[k]) for k in lag); q=min(1,need/A)
        for k in lag: x[k]+=(b[k]-a[k])*q; need-=(b[k]-a[k])*q*W[k]
    for k in sorted(lag,key=lambda k:-W[k]):
        if need>1e-12: d=min(100-x[k],need/W[k]); x[k]+=d; need-=d*W[k]
    return x
if __name__=='__main__':
    for n in ('Uzbekistan','Kazakhstan','Kyrgyzstan','France','United States','Eritrea'): print(n,round(s(v[n]),4),suggest(n))
    for me,to in (('Uzbekistan','Viet Nam'),('Kazakhstan','Estonia'),('France','United States'),('Eritrea','Haiti')):
        g=[W[k]*(v[to][k]-v[me][k]) for k in range(6)]; print(me,'->',to,'gap',round(sum(g),4),[round(x,4) for x in g])
        for way in ('short','even'):
            x=plan(me,to,way); print('  ',way,[round(q,4) for q in x],'raised',round(sum(x)-sum(v[me]),4),'score',round(s(x),4),'rank',rank(x,me),'goal rank',rank(v[to],to))
