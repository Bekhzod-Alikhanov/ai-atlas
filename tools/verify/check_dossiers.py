# Every dossier opened by another program: text and numbers against the source table, links, fonts, page count.
import csv,sys,re,glob,math,pymupdf
sys.path.insert(0,sys.argv[0].rsplit('/',1)[0]); sys.stdout.reconfigure(encoding='utf-8')
import goal as G
rows=G.rows; v=G.v; W=G.W; s=G.s; pub={r['name']:int(r['rank']) for r in rows}; page={r['name']:r['pdf_page'] for r in rows}
PIL=['Policy capacity','AI infrastructure','Governance','Public sector adoption','Development & diffusion','Resilience']
N=len(v); world=[sum(x[k] for x in v.values())/N for k in range(6)]
grp=[[0,2,3],[1,4],[5]]
def alone(n,g):
    f=lambda x:sum(W[k]*x[k] for k in grp[g])/sum(W[k] for k in grp[g]); return 1+sum(f(y)>f(v[n])+1e-9 for m,y in v.items() if m!=n)
half=lambda x:(f'{x-1e-7:.2f}',f'{x+1e-7:.2f}')
sgn=lambda x:{'0.00'} if abs(x)<.0049 else {t.replace('-','–') for t in (f'{x-1e-7:+.2f}',f'{x+1e-7:+.2f}')}|({'0.00'} if abs(x)<.0050001 else set())
import unicodedata
slug=lambda n: 'terraces-'+re.sub('-+','-',''.join(c if c.isalnum() else '-' for c in unicodedata.normalize('NFD',n.lower()) if not unicodedata.combining(c))).strip('-')+'-2026.pdf'
bad=nums=0; sizes=[]; pages={}
def lines(doc):
    out=[]
    for i,p in enumerate(doc):
        ws=sorted((round(w[3],0),w[0],w[4]) for w in p.get_text('words')); rowsd={}
        for y,x,t in ws: rowsd.setdefault((i,y),[]).append((x,t))
        out+= [(k,[t for _,t in sorted(r)]) for k,r in sorted(rowsd.items())]
    return out
for n in v:
    f=f'{sys.argv[1]}/{slug(n)}'; doc=pymupdf.open(f); sizes.append(len(open(f,'rb').read())); pages[len(doc)]=pages.get(len(doc),0)+1
    text=re.sub(r'\s+',' ',' '.join(p.get_text() for p in doc)); L=lines(doc); err=[]
    def row(start,pg,size=6): 
        a=start.split(); return next((r[len(a):] for (i,_),r in L if i==pg and r[:len(a)]==a and len(r)==len(a)+size),None)
    if n not in text: err.append('name')
    for k,p in enumerate(PIL):
        r=row(p,0); x=v[n]; up=x[:]; up[k]=min(100,x[k]+10)
        want=[{f'{W[k]*100:.0f}%'},{f'{x[k]:.2f}'},{f'{world[k]:.1f}'},{str(1+sum(y[k]>x[k] for y in v.values()))},set(half(W[k]*(100-x[k]))),{str(G.rank(up,n))}]
        if not r or len(r)!=6 or any(a not in b for a,b in zip(r,want)): err.append((p,r,want))
        nums+=6
    r=row('Together',0,2)
    if not r or r[0] not in half(s(v[n])) or r[1] not in half(100-s(v[n])): err.append(('together',r))
    big=[r for (i,_),r in L if i==0 and len(r)==6 and all(t.isdigit() for t in r)]
    if not big or [int(t) for t in big[0][:4]]!=[pub[n],alone(n,0),alone(n,1),alone(n,2)]: err.append(('weights',big[:1]))
    nums+=6
    m=re.search(r'Way to a goal: (.+?) \1 is (\d+)\w\w, ([\d.]+) points ahead',text)
    if n=='United States':
        if m or 'Nobody is ahead' not in text: err.append('goal of the first')
    else:
        c=G.suggest(n); want=(c[1] if len(c)>1 else c[0])[0] if c else None
        if not m or m[1]!=want or int(m[2])!=pub[want] or m[3] not in half(s(v[want])-s(v[n])): err.append(('goal',m and m.groups(),want))
        else:
            sh,ev=G.plan(n,want,'short'),G.plan(n,want,'even')
            for k,p in enumerate(PIL):
                r=row(p,1); w=[{f'{W[k]*100:.0f}%'},{f'{v[n][k]:.2f}'},{f'{v[want][k]:.2f}'},sgn(W[k]*(v[want][k]-v[n][k])),set(half(sh[k])),set(half(ev[k]))]
                if not r or len(r)!=6 or any(a not in b for a,b in zip(r,w)): err.append((p,r,w))
                nums+=6
            r=row('Overall score',1,5); w=[half(s(v[n])),half(s(v[want])),sgn(s(v[want])-s(v[n])),half(s(sh)),half(s(ev))]
            if not r or any(a not in b for a,b in zip(r,w)): err.append(('sum',r,w))
            nums+=5
            if f'{n} p. {page[n]}, {want} p. {page[want]}.' not in text: err.append('source pages')
    urls={l['uri'] for p in doc for l in p.get_links()}
    if len(urls)!=2 or doc.metadata['title'].split('.')[0] not in n.replace('.','') and n not in doc.metadata['title']: err.append(('links',urls,doc.metadata['title']))
    if '\ufffd' in text or '?' in text: err.append('characters')
    if err: bad+=1; print('BAD',n,err[:2])
print(len(v),'files,',nums,'numbers, BAD',bad,'| pages',pages,'| KB',min(sizes)//1024,'to',max(sizes)//1024,'mean',sum(sizes)//len(sizes)//1024)
