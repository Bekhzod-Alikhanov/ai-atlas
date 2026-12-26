# Independent geometry: ranks over the whole triangle of weights, without any code of the project.
import csv,numpy as np
P=["policy_capacity","ai_infrastructure","governance","public_sector_adoption","development_diffusion","resilience"]; W=np.array([.10,.30,.10,.10,.25,.15]); G=[[0,2,3],[1,4],[5]]
R=list(csv.DictReader(open('data/processed/gairi-2026.csv',encoding='utf-8'),delimiter=';')); N=[r['name'] for r in R]
V=np.array([[float(r[p]) for p in P] for r in R]); pub={r['name']:int(r['rank']) for r in R}
def pole(x): x=np.asarray(x,float); return np.stack([(x[...,g]*W[g]).sum(-1)/W[g].sum() for g in G],-1)
Q=pole(V)
DIR=np.array([[np.cos(t),np.sin(t)] for t in np.arange(12)*np.pi/6+.13]); 
def spots(D,eps=2e-6):
    """Points beside every crossing of the lines D.w=0, and beside the corners: every cell has one."""
    L=np.vstack([D,np.eye(3)]); i,j=np.triu_indices(len(L),1); X=np.cross(L[i],L[j]); s=X.sum(1); ok=np.abs(s)>1e-9; X=X[ok]/s[ok,None]; X=X[(X>=-1e-9).all(1)]
    a=(X[:,None,:2]+eps*DIR[None]).reshape(-1,2); w=np.column_stack([a,1-a.sum(1)]); return w[(w>0).all(1)]
def rank(D,w): return 1+(D@w.T>1e-9*0+0).sum(0)
def diff(i,q=None): return np.delete(Q,i,0)-(Q[i] if q is None else q)
def extremes(i):
    D=diff(i); r=rank(D,spots(D)); return int(r.min()),int(r.max())
def clip(poly,d):
    out=[]
    for a,b in zip(poly,poly[1:]+poly[:1]):
        x,y=d@a,d@b
        if x>=0: out.append(a)
        if x*y<0: out.append(a+(b-a)*x/(x-y))
    return out
def share(d):
    """Part of the triangle where d.w > 0, exact."""
    p=clip(list(np.eye(3)),np.asarray(d,float))
    if len(p)<3: return 0.
    q=np.array(p)[:,:2]; x,y=q.T; return abs((x*np.roll(y,-1)-y*np.roll(x,-1)).sum())
def word(s):
    if s<=1e-12: return None
    if s>=1-1e-9: return 'the whole map'
    if s>=.995: return 'almost the whole map'
    return '<1% of the map' if s<.005 else f'{s*100:.0f}% of the map'
def reach(i,q,n=500):
    """Share of the map gained by a reform (dense grid) and the most places at one point (beside every crossing)."""
    q=pole(q); A,B=diff(i),diff(i,q); g=np.array([((a+1/3)/n,(b+1/3)/n) for a in range(n) for b in range(n-a)]+[((a+2/3)/n,(b+2/3)/n) for a in range(n-1) for b in range(n-1-a)]); g=np.column_stack([g,1-g.sum(1)])
    d=rank(A,g)-rank(B,g); w=spots(np.vstack([A,B])); m=0
    for k in range(0,len(w),200000): m=max(m,int((rank(A,w[k:k+200000])-rank(B,w[k:k+200000])).max()))
    return (d>0).mean(),m
