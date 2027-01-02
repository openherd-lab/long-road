"""combs.py PICTURE.webp OUT.webp: a fir's boughs made anew from the single twig on its own picture. fine.py made them
of small copies of whole boughs, and their twigs ran into each other: against the sky that was a net. Here they grow
as a spruce's do: twigs to both sides, all swept forward and side by side, so none closes a loop with the next. Each
bough keeps its place and its outline."""
import sys,os;sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from PIL import Image
from bake import bleed
from fine import BOUGHS,own
SCALE=.40  # of the twig, beside how large it is on the picture
APART,SMALLER=.060,.034  # from one twig to the next along the bough, and along a twig, 0 to 1 of the picture
LIGHTER=1.16
def young(u):
    """This year's needles are pale and a little yellow, those further in old and dark: `u` from the bough, 0, to a twig's end, 1. Without it a bough is one even cloth from ten metres on."""
    return np.interp(u,(0,.35,.75,1),(.48,.72,1.08,1.24))*(1+max(u-.6,0)/.4*np.array([.05,-.02,-.06]))
def combs(a,size=1024,seed=11):
    R=np.random.default_rng(seed);W=size*2;n=a.shape[0];y,x=np.mgrid[0:n,0:n]/n;p=a.copy();p[...,:3]*=p[...,3:]
    (rx,ry),(tx,ty)=BOUGHS['twig'];lone=p*own('twig',x,y)[...,None];lone=Image.fromarray((lone*255+.5).astype('u1'),'RGBA')
    natural=np.hypot(tx-rx,ty-ry)*SCALE;straight=np.arctan2(ty-ry,tx-rx);k=SCALE*W/n;little=lone.resize((int(n*k),)*2,Image.LANCZOS);m=little.width;out=np.zeros((W,W,4),'f4')
    def piece(at,turn,share,tone,keep):
        """One length of twig from `at`, `share` of it, the far end."""
        turn-=straight;c,s=np.cos(turn),np.sin(turn);r=int(natural*W)+6;X,Y=int(at[0]*W),int(at[1]*W)
        t=np.asarray(little.transform((2*r,2*r),Image.AFFINE,(c,s,rx*m+(1-share)*(tx-rx)*m-c*r-s*r,-s,c,ry*m+(1-share)*(ty-ry)*m+s*r-c*r),Image.BICUBIC),'f4')/255
        x0,y0,x1,y1=max(X-r,0),max(Y-r,0),min(X+r,W),min(Y+r,W)
        if x1<=x0 or y1<=y0: return
        t=t[y0-Y+r:y1-Y+r,x0-X+r:x1-X+r].copy();v,u=np.mgrid[y0:y1,x0:x1]/W
        along=(u-at[0])*np.cos(turn+straight)+(v-at[1])*np.sin(turn+straight);t*=(own(keep,u,v)&(u>.002)&(u<.998)&(v<.998)&(along>-.004))[...,None];t[...,:3]*=tone
        o=out[y0:y1,x0:x1];o[:]=t+o*(1-t[...,3:])
    def comb(at,turn,long,tone,keep,of=(0,1)):
        """A twig as long as it has to be, its needles always of one size. `of`: where it begins and ends on the way out."""
        d=np.array([np.cos(turn),np.sin(turn)]);step=natural*.72;far=max(long-natural,0)
        for q in np.arange(0,far,step): piece(at+d*q,turn,1,tone*young(np.interp(q/long,(0,1),of)),keep)
        piece(at+d*far,turn,min(long/natural,1),tone*young(of[1]),keep)
    for name,(root,tip) in BOUGHS.items():
        if name=='twig': continue
        root,tip=np.array(root),np.array(tip);long=np.hypot(*(tip-root));way=(tip-root)/long;side=np.array([-way[1],way[0]]);ahead=np.arctan2(way[1],way[0])
        on=(a[...,3]>.4)&own(name,x,y);t=(x[on]-root[0])*way[0]+(y[on]-root[1])*way[1];s=(x[on]-root[0])*side[0]+(y[on]-root[1])*side[1];cells=np.clip((t/long*12).astype(int),0,11)
        wide=np.array([[np.percentile((s*f)[cells==c],96) if (cells==c).any() else .01 for c in range(12)] for f in(1,-1)])
        # those behind first, in the shade; towards the tip they lie on those before them
        for tone,gap in((.62,APART*1.25),(1.,APART)):
            for f in(1,-1):
                for t in np.arange(.05*long+R.uniform(0,gap),long*.94,gap):
                    t+=R.uniform(-.2,.2)*gap;u=t/long;turn=np.radians(R.uniform(47,56)*(1-.35*u));L=np.interp(min(u+.10,1)*12-.5,np.arange(12),wide[0 if f>0 else 1])/np.sin(turn)*R.uniform(.62,1.10);L=np.clip(L,.03,(long-t)*.8+.03)
                    shade=tone*R.uniform(.86,1.12);start=root+way*t;d=ahead+turn*f;along=np.array([np.cos(d),np.sin(d)])
                    # the small ones on it go the bough's own way or straight on, never back, so they meet nothing
                    for q in np.arange(.22*L,L*.86,SMALLER):
                        for g in(1,-1): comb(start+along*(q+R.uniform(-.004,.004)),d+np.radians(R.uniform(34,46))*g,min((L-q)*.55,.055)*R.uniform(.75,1.1)+.012,shade*.94,name,(q/L*.8,min(q/L+.15,1)))
                    comb(start,d,L,shade,name)
            comb(root+way*long*.80,ahead,long*.20,tone,name,(.5,1))
        v,u=np.mgrid[0:W,0:W]/W;t=(u-root[0])*way[0]+(v-root[1])*way[1];s=abs((u-root[0])*side[0]+(v-root[1])*side[1])
        w_=np.clip((.0042*(1-.75*t/long)-s)*W+.5,0,1)*((t>=0)&(t<long*.88));bark=np.array([.17,.125,.075,1],'f4');out=out*(1-w_[...,None])+bark*w_[...,None]
    whole=np.asarray(Image.fromarray((p*255+.5).astype('u1'),'RGBA').resize((W,W),Image.LANCZOS),'f4')/255;v,u=np.mgrid[0:W,0:W]/W;lone=(u<.155)&(v<.45);out[lone]=whole[lone]
    o=out.reshape(size,2,size,2,4).mean((1,3));o[...,:3]/=np.maximum(o[...,3:],1e-4)
    # as light as they were, and a little more: twigs that lie side by side shade each other in the game, too
    light=lambda q:(q[...,:3]*q[...,3:]).sum()/q[...,3].sum();o[:,160:,:3]*=light(a[:,160*n//1024:])/light(o[:,160:])*LIGHTER;return np.clip(o,0,1)
if __name__=='__main__':
    a=np.asarray(Image.open(sys.argv[1]).convert('RGBA'),'f4')/255;o=combs(a);x=np.linspace(0,1,1024)[None];y=x.T
    for k in BOUGHS: q=own(k,np.broadcast_to(x,(1024,1024)),np.broadcast_to(y,(1024,1024)));print(k,'covers',round(float(a[...,3][q].mean()),3),'now',round(float(o[...,3][q].mean()),3),'light',a[...,:3][q&(a[...,3]>.5)].mean().round(3),o[...,:3][q&(o[...,3]>.5)].mean().round(3))
    Image.fromarray((bleed(o).clip(0,1)*255+.5).astype('u1')).save(sys.argv[2],quality=64,alpha_quality=50,method=6,exact=True)
