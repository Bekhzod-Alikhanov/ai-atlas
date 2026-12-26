import json,sys,re,random
sys.path.insert(0,sys.argv[0].rsplit('/',1)[0])
from goal import *
if sys.argv[1]=='plan':
    random.seed(11); names=list(v); c=[['Uzbekistan','Viet Nam'],['Uzbekistan','Czechia'],['Kazakhstan','Estonia'],['France','United States'],['Eritrea','Haiti'],['Kyrgyzstan','Georgia'],['Tajikistan','Kyrgyzstan'],['Turkmenistan','Tajikistan']]
    while len(c)<18:
        a,b=random.sample(names,2)
        if 0.3<s(v[b])-s(v[a])<25: c.append([a,b])
    print(json.dumps(c,ensure_ascii=False)); sys.exit()
G=[[0,2,3],[1,4],[5]]
pole=lambda x:[sum(W[k]*x[k] for k in g)/sum(W[k] for k in g) for g in G]
def lead(a,b,n=260):
    p,q=pole(a),pole(b); h=t=0
    for i in range(n):
        for j in range(n-i):
            w=((i+1/3)/n,(j+1/3)/n); w=(*w,1-w[0]-w[1]); t+=1; h+=sum((x-y)*z for x,y,z in zip(p,q,w))>0
    return h/t
def share(text):
    if 'nowhere' in text or 'passed on the whole map' in text: return 0,0
    if 'almost the whole map' in text: return .995,1
    if 'the whole map' in text: return 1,1
    m=re.search(r'(<?)(\d+)% of the map',text); p=int(m[2])/100
    return (0,.005) if m[1] else (p-.005,p+.005)
bad=0
for me,to,res in json.load(open(sys.argv[1],encoding='utf-8')):
    for way in ('short','even'):
        r=res[way]; x=plan(me,to,way); ok={}
        col=5 if way=='short' else 6
        ok['plan']=all(abs(float(r['table'][k][col])-x[k])<.0051 for k in range(6))
        ok['gap']=all(abs(float(r['table'][k][4])-W[k]*(v[to][k]-v[me][k]))<.0051 for k in range(6)) and abs(float(r['table'][6][4])-(s(v[to])-s(v[me])))<.0051
        ok['rank']=r['rank']==rank(x,me)
        pts=float(re.search(r'Add ([\d.]+) points in (\d)',r['way'])[1]); n=int(re.search(r'in (\d) pillar',r['way'])[1])
        ok['points']=abs(pts-(sum(x)-sum(v[me])))<.0501 and n==sum(x[k]-v[me][k]>5e-4 for k in range(6))
        lo,hi=share(r['way']); L=lead(v[to],x); ok['after']=lo-.006<=L<=hi+.006
        lo,hi=share(r['before']); L0=lead(v[to],v[me]); ok['before']=lo-.006<=L0<=hi+.006
        b=not all(ok.values()); bad+=b; print('BAD' if b else 'ok ',me,'->',to,way,r['rank'],r['way'][:60],ok if b else '')
print('BAD',bad)
