#!/usr/bin/env python3
"""Traces the shield drawings into crates/core/src/shields.rs.

Needs numpy, opencv-python-headless, scipy and potracer (GPL, only used here).
"""
from pathlib import Path
import potrace
HERE = Path(__file__).resolve().parent
import sys, numpy as np, cv2, potrace
from scipy import ndimage as ndi
img=cv2.imread(str(HERE / "shields-reference.png"), 0)
S=8
big=cv2.resize(img,None,fx=S,fy=S,interpolation=cv2.INTER_CUBIC)[:300*S]
# label strip is below y=295; vertical bar at the right edge is not part of a shield
big[:, 1355*S:]=255
dark=big<215
lab,n=ndi.label(dark)
objs=ndi.find_objects(lab)
outs=[]
for i,o in enumerate(objs,1):
    h=o[0].stop-o[0].start; w=o[1].stop-o[1].start
    if h>200*S and w>100*S: outs.append((o[1].start,i))
outs.sort()
kept=[]
for x0,i in outs:
    if kept and x0 < objs[kept[-1][1]-1][1].stop: continue
    kept.append((x0,i))
outs=kept
print("outer outlines",len(outs))
res={}
for name,(x0,i) in zip(["federal","toll","state","rural","cycle"],outs):
    o=objs[i-1]; pad=4*S
    sl=(slice(max(o[0].start-pad,0),o[0].stop+pad),slice(o[1].start-pad,o[1].stop+pad))
    d=dark[sl]
    A=ndi.binary_fill_holes(lab[sl]==i)
    ys,xs=np.nonzero(A); bx0,bx1,by0,by1=xs.min(),xs.max()+1,ys.min(),ys.max()+1
    W,H=bx1-bx0,by1-by0
    A=A[by0:by1,bx0:bx1]; d=d[by0:by1,bx0:bx1]
    l2,n2=ndi.label(d)
    sizes={k:ndi.binary_fill_holes(l2==k).sum() for k in range(1,n2+1)}
    order=sorted(sizes,key=sizes.get,reverse=True)
    ring=None
    for k in order:
        f=ndi.binary_fill_holes(l2==k)
        if f.sum()<0.95*A.sum(): ring=k; break
    R=l2==ring; B=ndi.binary_fill_holes(R)
    holes=B&~R
    l3,n3=ndi.label(holes)
    hs=sorted(range(1,n3+1),key=lambda k:(l3==k).sum(),reverse=True)[:2]
    hs.sort(key=lambda k:np.nonzero(l3==k)[0].mean())
    top=ndi.binary_fill_holes(l3==hs[0]); bot=ndi.binary_fill_holes(l3==hs[1])
    print(name,"aspect %.3f"%(W/H),"parts",len(hs))
    ink=(big[sl][by0:by1,bx0:bx1]<128)
    for part,hole in (("top",top),("bot",bot)):
        li,ni=ndi.label(ink&ndi.binary_erosion(hole,iterations=S))
        boxes=[b for k,b in enumerate(ndi.find_objects(li),1) if (li[b]==k).sum()>30*S]
        boxes.sort(key=lambda b:b[1].start)
        for b in boxes: print("  ",part,"box u %.3f-%.3f v %.3f-%.3f"%(b[1].start/W,b[1].stop/W,b[0].start/H,b[0].stop/H))
    res[name]=dict(A=A,B=B,top=top,bot=bot,ink=ink&ndi.binary_erosion(top,iterations=S))


def trace(mask, W, H, sym=True, sigma=6.0, tol=2.5, turd=80):
    m=mask.astype(float)
    if sym: m=(m+m[:, ::-1])/2
    m=ndi.gaussian_filter(np.pad(m,20),sigma)>0.5
    # potracer fills the False pixels
    path=potrace.Bitmap(~m).trace(turdsize=turd,alphamax=1.0,opticurve=True,opttolerance=tol)
    P=lambda p: (round((p.x-20)/W,4), round((p.y-20)/H,4))
    out=[]
    for c in path:
        out.append("Move(%s, %s)"%P(c.start_point))
        for s in c.segments:
            if s.is_corner:
                out.append("Line(%s, %s)"%P(s.c)); out.append("Line(%s, %s)"%P(s.end_point))
            else:
                out.append("Cubic(%s, %s, %s, %s, %s, %s)"%(P(s.c1)+P(s.c2)+P(s.end_point)))
        out.append("Close")
    return out, len(path)

src=['//! Route shield outlines traced from the SII-7, SII-9, SII-10 and SII-16 drawings.',
     '//! Unit coordinates of the shield board; see `tools/trace_shields.py`.','',
     'use crate::geom::Seg::{self, *};','']
def const(name, segs):
    src.append("#[rustfmt::skip]\npub const %s: &[Seg] = &[\n    %s,\n];\n"%(name, ",\n    ".join(segs)))
for name in ["federal","state","rural","cycle"]:
    d=res[name]; H,W=d["A"].shape
    for part,key in (("BOARD","A"),("BAND","B"),("TOP","top"),("BOTTOM","bot")):
        segs,n=trace(d[key],W,H)
        print(name,part,n,len(segs))
        const(f"{name.upper()}_{part}",segs)
    if name=="cycle":
        segs,n=trace(d["ink"],W,H,sym=False,sigma=2.5,tol=0.2,turd=40)
        print("bike",n,len(segs)); const("BICYCLE",segs)
open(HERE.parent / "crates/core/src/shields.rs", "w").write("\n".join(src))

