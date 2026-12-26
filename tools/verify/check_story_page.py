# The story as it stands on the page against the source tables: every row, every stage rank, every source.
import csv,json,sys,re
sys.stdout.reconfigure(encoding='utf-8')
P=['policy_capacity','ai_infrastructure','governance','public_sector_adoption','development_diffusion','resilience']; W=[.10,.30,.10,.10,.25,.15]; G=[[0,2,3],[1,4],[5]]
def load(y): return {r['name']:([float(r[p]) for p in P],int(r['rank']),r['pdf_page']) for r in csv.DictReader(open(f'data/processed/gairi-{y}.csv',encoding='utf-8'),delimiter=';')}
A,B=load(2025),load(2026); C=['Kazakhstan','Uzbekistan','Kyrgyzstan','Tajikistan','Turkmenistan']
s=lambda x,w:sum(a*b for a,b in zip(x,w))
def rk(D,x,w,me): return 1+sum(s(v[0],w)>s(x,w)+1e-9 for n,v in D.items() if n!=me)
def alone(g): return [W[k]/sum(W[i] for i in G[g]) if k in G[g] else 0 for k in range(6)]
def up(c): x=B[c][0][:]; x[1]=min(100,x[1]+10); return x
ten=[rk(B,up(c),W,c) for c in C]; pub=[B[c][1] for c in C]
pole=lambda g:[rk(B,B[c][0],alone(g),c) for c in C]
want=[[('Rank in 2026',pub),('Overall',[f'{s(B[c][0],W):.2f}' for c in C])],
 [('Rank in 2025',[A[c][1] for c in C]),('2025 scores',[rk(A,A[c][0],W,c) for c in C]),('Rank in 2026',pub)],
 [('Policy',[f'{B[c][0][0]:.2f}' for c in C]),('Rank if',pole(0))],[('AI infra',[f'{B[c][0][1]:.2f}' for c in C]),('Rank if',pole(1))],
 [('In the report',None),('AI infra',[f'{B[c][0][1]:.2f}' for c in C])],[('In the reports',None),('Governance',[f'{B[c][0][2]:.2f}' for c in C])],
 [('Resilience',[f'{B[c][0][5]:.2f}' for c in C]),('Rank if',pole(2))],[('Rank in 2026',pub),('Rank with',ten)]]
stage=[pub,pub,pole(0),pole(1),pole(1),pole(0),pole(2),ten]
bad=n=0
for i,(rows,tags,facts) in enumerate(json.load(open(sys.argv[1],encoding='utf-8'))):
    ok=len(rows)==len(want[i])
    for r,(lab,v) in zip(rows,want[i]):
        ok&=r[0].startswith(lab) and len(r)==7 and r[6].strip()!=''
        if v: ok&=[str(q) for q in v]==r[1:6]; n+=5
        if 'Report 2026' in r[6] and v: ok&={B[c][2] for c in C}<=set(re.findall(r'\d+',r[6]))
    ok&=[re.search(r'\d+$',t.strip())[0] for t in tags]==[str(q) for q in stage[i]]; n+=5
    ok&=all(re.search(r'(Report|Methodology) 20\d\d, p\. \d+$',f[0].strip()) and f[1].startswith('https://oxfordinsights.com/') for f in facts)
    bad+=not ok; print('ok ' if ok else 'BAD',i+1,len(rows),'rows',len(facts),'facts',[t.strip() for t in tags] if not ok else '',rows if not ok else '')
print(n,'numbers, BAD',bad)
