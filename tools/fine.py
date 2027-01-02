"""fine.py: a fir's boughs made anew from small copies of themselves. In the pack a twig is as thick as an arm once
the tree stands in the game, and its needles as long as a hand; here each bough keeps its outline and its place on
the picture, but carries many twigs about a third as thick. ready.py calls `boughs`."""
import numpy as np
from PIL import Image
# Each bough on the picture, 0 to 1: where it grows from, its tip, and the part of the picture that's its own.
BOUGHS=dict(large=((1.0,.285),(.19,.305)),long=((0.,.745),(.655,.727)),small=((.80,.585),(.81,.98)),twig=((.095,.05),(.102,.355)))
SCALE=.37
def own(name,x,y):
    low=np.where(x<.6,.525,.583);large=(y<low)&(x>.155);small=(x>.655)&~large
    return dict(large=large,small=small,long=~large&~small&(y>.45),twig=(x<.155)&(y<.45))[name]
def boughs(a,size=1024,seed=7):
    """`a`: the pack's picture, RGBA 0 to 1, square and large. Returns the new one, `size` across."""
    R=np.random.default_rng(seed);W=size*2;n=a.shape[0];y,x=np.mgrid[0:n,0:n]/n
    parts={}
    for name,(root,tip) in BOUGHS.items():
        b=a*own(name,x,y)[...,None];root,tip=np.array(root),np.array(tip);way=(tip-root)/np.linalg.norm(tip-root);side=np.array([-way[1],way[0]])
        on=b[...,3]>.4;t=((x[on]-root[0])*way[0]+(y[on]-root[1])*way[1]);s=((x[on]-root[0])*side[0]+(y[on]-root[1])*side[1]);long=np.linalg.norm(tip-root)
        cells=np.clip((t/long*12).astype(int),0,11);wide=np.array([[np.percentile((s*f)[(cells==c)],97) if (cells==c).any() else .01 for c in range(12)] for f in(1,-1)])
        # premultiplied, so that no edge turns dark when it's made smaller
        p=b.copy();p[...,:3]*=p[...,3:];parts[name]=(Image.fromarray((np.clip(p,0,1)*255+.5).astype('u1'),'RGBA'),root,way,side,long,wide)
    out=np.zeros((W,W,4),'f4')
    def put(at,way,long,tone,keep):
        # the one that's about as long by nature, so that all needles are of one size
        near=sorted(parts,key=lambda k:abs(np.log(parts[k][4]*SCALE/long)));name=near[int(R.random()<.25 and long>.16)]
        im,root,own_way,_,own_long,_=parts[name];k=long/own_long*W/n
        small=im.resize((max(int(n*k),1),)*2,Image.LANCZOS);m=small.width
        turn=np.arctan2(way[1],way[0])-np.arctan2(own_way[1],own_way[0]);c,s=np.cos(turn),np.sin(turn);r=int(long*W*1.05)+4
        px,py=int(at[0]*W),int(at[1]*W);X0=px-r;Y0=py-r
        # the output's pixel (u,v) comes from the small picture's root + turned back (u-r,v-r)
        q=(c,s,root[0]*m-c*r-s*r,-s,c,root[1]*m+s*r-c*r)
        t=np.asarray(small.transform((2*r,2*r),Image.AFFINE,q,Image.BICUBIC),'f4')/255
        x0,y0,x1,y1=max(X0,0),max(Y0,0),min(X0+2*r,W),min(Y0+2*r,W)
        if x1<=x0 or y1<=y0: return
        t=t[y0-Y0:y1-Y0,x0-X0:x1-X0].copy();v,u=np.mgrid[y0:y1,x0:x1]/W;inside=own(keep,u,v)&(u>.002)&(u<.998)&(v<.998)
        if t[~inside][:,3].sum()>.01*t[...,3].sum() and long>.05: return put(at,way,long*.88,tone,keep)
        t*=inside[...,None];t[...,:3]*=tone
        o=out[y0:y1,x0:x1];o[:]=t+o*(1-t[...,3:])
    for name,(im,root,way,side,long,wide) in parts.items():
        if name=='twig': continue
        half=lambda t,f: np.interp(t*12-.5,np.arange(12),wide[0 if f>0 else 1])
        # a few in the shade below, then those on top, with air between them
        for tone,first,step in((.66,.25,.6),(1.,.07,.205 if name!='small' else .25)):
            for t in np.arange(first,.93 if name!='small' else .72,step):
                for f in(1,-1):
                    t=t+R.uniform(-.2,.2)*step
                    angle=np.radians(R.uniform(40,60)*(1-.4*t))*f;c,s=np.cos(angle),np.sin(angle);w=way*c+side*s
                    L=min(max(half(min(t+.12,1),f)*R.uniform(.80,1.15)/abs(s),.07),(1-t)*long*.62+.03)
                    put(root+way*t*long,w,L,tone*R.uniform(.88,1.08),name)
            put(root+way*long*.78,way,long*.23,tone,name) if tone==1. else None
        # the wood it all hangs on
        v,u=np.mgrid[0:W,0:W]/W;t=(u-root[0])*way[0]+(v-root[1])*way[1];s=abs((u-root[0])*side[0]+(v-root[1])*side[1])
        a_=np.clip((.0042*(1-.75*t/long)-s)*W+.5,0,1)*((t>=0)&(t<long*.9));out=out*(1-a_[...,None])+np.dstack([np.full_like(u,c) for c in(.17,.125,.075)]+[np.ones_like(u)])*a_[...,None]
    # the single twig stays as it is
    lone=np.asarray(Image.fromarray((np.clip(a,0,1)*255+.5).astype('u1'),'RGBA').resize((W,W),Image.LANCZOS),'f4')/255;v,u=np.mgrid[0:W,0:W]/W;k=(u<.155)&(v<.45);lone[...,:3]*=lone[...,3:];out[k]=lone[k]
    o=out.reshape(size,2,size,2,4).mean((1,3));o[...,:3]/=np.maximum(o[...,3:],1e-4);return np.clip(o,0,1)
def needles(a,seed=3,bold=1):
    """A pine's tufts with single needles at their edge. `a`: the boughs' picture, RGBA 0 to 1, 2048 across, where each
    tuft is a smooth oval with needles only painted on, like a leaf. Its edge is worn back, and needles reach out again
    to about where it was. `bold`: how much longer and thicker than a tree needs that is small on the screen. Returns it
    half as large."""
    import cv2
    R=np.random.default_rng(seed);n=a.shape[0]*2;p=a.astype('f4').copy();p[...,:3]*=p[...,3:];p=cv2.resize(p,(n,n),interpolation=cv2.INTER_LINEAR)
    on=p[...,3]>.5;c=np.clip(p[...,:3]/np.maximum(p[...,3:],.02),0,1);green=c[...,1]>c[...,0]*1.03
    # twigs, red or dark, stay as they are
    leaf=cv2.morphologyEx(cv2.medianBlur((on&green).astype('u1'),9),cv2.MORPH_CLOSE,np.ones((9,9),'u1'))>0;leaf&=on;wood=on&~leaf&~green
    inside=cv2.distanceTransform(leaf.astype('u1'),cv2.DIST_L2,5);room=cv2.dilate(on.astype('u1'),cv2.getStructuringElement(cv2.MORPH_ELLIPSE,(25,25)))
    # how far it's worn back differs from place to place, so that no smaller oval is left
    rough=cv2.GaussianBlur(R.random(leaf.shape).astype('f4'),(0,0),6);rough=(rough-rough.mean())/rough.std()
    stays=wood|(leaf&(inside>14*bold+6*rough));out=np.dstack([c*stays[...,None],stays]).astype('f4')
    soft=cv2.GaussianBlur(leaf.astype('f4'),(0,0),12);gy,gx=np.gradient(soft);y,x=np.nonzero(leaf&(inside>12*bold)&(inside<40*bold))
    # those further in lie below, in the tuft's own shade; the outer ones catch the light
    some=R.permutation(len(y))[:int(len(y)*.034/bold)];some=some[np.argsort(-inside[y[some],x[some]])]
    for j,i in zip(y[some],x[some]):
        way=-np.array([gx[j,i],gy[j,i]])
        if np.hypot(*way)<1e-4: continue
        turn=np.arctan2(way[1],way[0])+R.normal(0,.45);long=inside[j,i]+R.uniform(-8*bold,20);out_there=np.clip((long-inside[j,i]+8)/28,0,1);tone=np.clip(c[j,i]*(.5+.85*out_there+.25*(40-inside[j,i])/28)*R.uniform(.8,1.2),0,1)
        v,u=max(j-140,0),max(i-140,0)
        cv2.line(out[v:j+140,u:i+140],(int(i-u),int(j-v)),(int(i-u+np.cos(turn)*long),int(j-v+np.sin(turn)*long)),(*map(float,tone),1.),round((2 if R.random()<.6 else 3)*bold))
    out*=room[...,None];k=4;o=out.reshape(n//k,k,n//k,k,4).mean((1,3));o[...,:3]/=np.maximum(o[...,3:],1e-4);return np.clip(o,0,1)
