# Numbers in the sentences of the page that the earlier checks skipped: share of the map and most places of a reform, the leaders, the 48 ranks under six mixes.
import json,re,sys
sys.path.insert(0,sys.argv[0].rsplit('/',1)[0]); sys.stdout.reconfigure(encoding='utf-8')
import numpy as np, map as M
bad=n=0
for name,ch,rank,note,*_ in json.load(open(sys.argv[1]+'/reform.new.json',encoding='utf-8')):
    i=M.N.index(name); x=M.V[i].copy()
    for k,t in ch: x[k]=max(x[k],min(t,100))
    sh,pl=M.reach(i,x); m=re.search(r'Higher on (.+?)(?: of the map)?, by up to (\d+) places?',note) or re.search(r'One place higher on (.+?)(?: of the map)?\.',note); n+=2
    if pl==0: ok='No place gained' in note or 'Raise' in note or not m
    else:
        p=int(m[2]) if m.lastindex==2 else 1; t=m[1]; q=float(re.search(r'\d+',t)[0])/100 if re.search(r'\d',t) else 1.0
        ok=p==pl and (sh<.005 if '<' in t else abs(q-sh)<=.0065)
    bad+=not ok; print('ok ' if ok else 'BAD',name,ch,'|',note,'|',round(sh,4),pl)
g=1200; a,b=np.meshgrid(np.arange(g)+1/3,np.arange(g)+1/3); w=np.column_stack([a.ravel()/g,b.ravel()/g]); w=np.column_stack([w,1-w.sum(1)]); w=w[w[:,2]>0]
top=np.concatenate([(M.Q@w[k:k+100000].T).argmax(0) for k in range(0,len(w),100000)]); u,c=np.unique(top,return_counts=True); lead=sorted(((v/len(top),M.N[j]) for j,v in zip(u,c)),reverse=True)
L=json.load(open(sys.argv[1]+'/leaders.new.json',encoding='utf-8')); print('page',L); print('grid',[(round(v*100,2),m) for v,m in lead])
print(n,'numbers, BAD',bad)
