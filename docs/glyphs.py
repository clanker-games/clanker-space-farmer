"""Letters as polygons: each letter's outlines, every hole joined to its outside by a
cut of no width, so one polygon is one letter. Writes src/glyphs.rs."""
import sys
from fontTools.ttLib import TTFont
from fontTools.pens.recordingPen import DecomposingRecordingPen
CH=[chr(c) for c in range(32,127)]+['…','’','×']
def area(p): return sum(p[i][0]*p[(i+1)%len(p)][1]-p[(i+1)%len(p)][0]*p[i][1] for i in range(len(p)))/2
def inside(q,p):
    c=False;x,y=q
    for i in range(len(p)):
        (x1,y1),(x2,y2)=p[i],p[i-1]
        if (y1>y)!=(y2>y) and x<(x2-x1)*(y-y1)/(y2-y1)+x1: c=not c
    return c
def flat(font,ch,steps):
    gs=font.getGlyphSet();name=font.getBestCmap().get(ord(ch))
    if name is None: return None,[]
    pen=DecomposingRecordingPen(gs);gs[name].draw(pen);cs=[];cur=[]
    for op,a in pen.value:
        if op=='moveTo': cur=[a[0]]
        elif op=='lineTo': cur.append(a[0])
        elif op=='qCurveTo':
            pts=list(a)
            if pts[-1] is None:
                pts.pop();s0=((pts[-1][0]+pts[0][0])/2,(pts[-1][1]+pts[0][1])/2);cur=[s0];pts.append(s0)
            p0=cur[-1]
            for i,c in enumerate(pts[:-1]):
                e=pts[-1] if i==len(pts)-2 else ((c[0]+pts[i+1][0])/2,(c[1]+pts[i+1][1])/2)
                for s in range(1,steps+1):
                    t=s/steps;u=1-t;cur.append((u*u*p0[0]+2*u*t*c[0]+t*t*e[0],u*u*p0[1]+2*u*t*c[1]+t*t*e[1]))
                p0=e
        elif op=='curveTo':
            p0=cur[-1];b,c,e=a
            n=steps+1
            for s in range(1,n+1):
                t=s/n;u=1-t;cur.append(tuple(u**3*p0[k]+3*u*u*t*b[k]+3*u*t*t*c[k]+t**3*e[k] for k in(0,1)))
        elif op in('closePath','endPath'):
            if len(cur)>1 and cur[0]==cur[-1]: cur.pop()
            if len(cur)>2: cs.append(cur)
            cur=[]
    return gs[name].width,cs
def join(cs):
    cs=sorted(cs,key=lambda c:-abs(area(c)));outs=[]
    for c in cs:
        host=None
        for o in outs:
            if inside(c[0],o['p']) and (area(c)>0)!=(area(o['p'])>0): host=o;break
        if host: host['h'].append(c)
        else: outs.append({'p':c,'h':[]})
    res=[]
    for o in outs:
        p=o['p']
        for h in sorted(o['h'],key=lambda h:min(x for x,_ in h)):
            _,i,j=min(((a[0]-b[0])**2+(a[1]-b[1])**2,i,j) for i,a in enumerate(p) for j,b in enumerate(h))
            p=p[:i+1]+h[j:]+h[:j+1]+p[i:]
        res.append(p)
    return res
out=['//! Letters as outlines, made by `docs/glyphs.py`. Not written by hand.','//! From two fonts, one by Fontstage and one by the Fredoka project, both under the','//! SIL Open Font License 1.1: see `CREDITS.txt`.','',"/// How far to the next letter and the letter's outlines, in thousandths of its size, y down",'/// from the line it stands on.','pub type Glyph = (i16, &\'static [&\'static [(i16, i16)]]);','',"/// The letters after the ones from `' '` to `'~'`.","pub const MORE: [char; 3] = ['…', '’', '×'];",'']
for name,path,steps in(('LOUD',sys.argv[1],3),('PLAIN',sys.argv[2],2)):
    f=TTFont(path);u=f['head'].unitsPerEm;n=0
    out.append('#[rustfmt::skip]');out.append(f'pub const {name}: [Glyph; {len(CH)}] = [')
    for ch in CH:
        w,cs=flat(f,ch,steps)
        if w is None: print(name,'lacks',ch);w=300
        ps=[]
        for p in join(cs):
            q=[]
            for x,y in p:
                r=(round(x*1000/u),round(-y*1000/u))
                if not q or q[-1]!=r: q.append(r)
            ps.append(q);n+=len(q)
        out.append(f'    ({round(w*1000/u)}, &['+', '.join('&['+', '.join(f'({x}, {y})' for x,y in q)+']' for q in ps)+']),')
    out.append('];');out.append('');print(name,n,'points')
open(sys.argv[3],'w').write('\n'.join(out))
