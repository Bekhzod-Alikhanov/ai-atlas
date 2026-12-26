import csv,json,sys,random,re
sys.stdout.reconfigure(encoding='utf-8')
if sys.argv[1]=='plan':
    random.seed(7); rows=list(csv.DictReader(open(sys.argv[2],encoding='utf-8'),delimiter=';')); names=[r['name'] for r in rows]
    c=[['Uzbekistan',[[1,50]]],['Kazakhstan',[[5,70]]],['United States',[[0,100],[2,100]]],['Eritrea',[[k,100] for k in range(6)]],['Poland',[[1,60]]],['France',[[1,90]]]]
    for n in random.sample(names,10): c.append([n,[[k,random.randrange(40,201)/2] for k in random.sample(range(6),random.randint(1,4))]])
    print(json.dumps(c,ensure_ascii=False)); sys.exit()
rows=list(csv.DictReader(open(sys.argv[2],encoding='utf-8'),delimiter=';'))
P=['policy_capacity','ai_infrastructure','governance','public_sector_adoption','development_diffusion','resilience']; W=[.10,.30,.10,.10,.25,.15]
v={r['name']:[float(r[p]) for p in P] for r in rows}; pub={r['name']:int(r['rank']) for r in rows}
s=lambda x:sum(a*b for a,b in zip(x,W))
bad=0
for name,ch,rank,note,total,last,table in json.load(open(sys.argv[3],encoding='utf-8')):
    x=v[name][:]
    for k,t in ch: x[k]=max(x[k],min(t,100))
    same=x==v[name]; o=s(x); r=pub[name] if same else 1+sum(s(y)>o for m,y in v.items() if m!=name)
    exp_total=f"{s(v[name]):.2f}" + ("" if same else f" → {o:.2f}")
    k=ch[-1][0]; y=x[:]; y[k]=v[name][k]; b=s(y)
    L=sorted((v[name][k]+(s(z)-b)/W[k],m) for m,z in v.items() if m!=name and b<s(z)<=b+W[k]*(100-v[name][k]))
    start=1+sum(s(z)>b for m,z in v.items() if m!=name)
    T=[[str(start-i-1),m,f"{t:.2f}",f"+{t-v[name][k]:.2f}"] for i,(t,m) in enumerate(L)]
    # rounding of half cents may differ by 0.01
    near=lambda a,b: len(a)==len(b) and all(p[:2]==q[:2] and all(abs(float(c)-float(d))<.0101 for c,d in zip(p[2:],q[2:])) for p,q in zip(a,b))
    was=re.search(r'Was (\d+)',note); ok=(rank==r, abs(float(total.split(' ')[-1])-float(exp_total.split(' ')[-1]))<.0101, near(table,T), same or (was and int(was[1])==pub[name]))
    bad+=not all(ok); print('ok ' if all(ok) else 'BAD',name,ch,rank,total,f'{len(table)} rows','' if all(ok) else (ok,r,exp_total,T[:2],table[:2],note))
print('BAD',bad)
