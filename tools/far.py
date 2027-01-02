"""far.py SPECIES OUT: from OUT/SPECIES.webp and .bin, SPECIES-far.webp and -deep.webp.
The far picture of a plant is a picture of its near model, so nobody sees one become the other.
Sixteen sides, from the south on. Colour, and beside it how far each point is towards us, how open to
the sky, and whether it's wood."""
import numpy as np,cv2,struct,sys
from PIL import Image
SIDES=16
# pixels high: as many as it has on the screen where it takes over, or a few more
ROWS=dict(young=160,pine=448,pine2=448,fir=448,fir2=384,oak=256,leafy=256,shrub=128,scrub=128)
# how much one strand shades the next: a birch's hang so close that from afar they're one green sheet
STRANDS=dict(birch=.55,birch2=.55)
def combed(rgb,zb,a,much,wide,ss):
    """Darker where leaves lie behind those right beside them, lighter where they hang before them. On average nothing changes."""
    blur=lambda x:cv2.GaussianBlur(x,(0,0),2.2*ss)
    n=np.maximum(blur(a),1e-3);z=np.where(a>0,zb,0);off=(z-blur(z)/n)/wide
    t=np.tanh(off/max(np.abs(off[a>0]).mean(),1e-6)*.8)
    return np.clip(rgb*(1+much*(t-t[a>0].mean()))[...,None],0,1)
def card(a,cut=.42): return a>cut
def side(leaf,wood,atlas,yaw,wide,tall,w,h,much=0,ss=3):
    """leaf, wood: vertices (rows of ten, as in the .bin) and triangles. Metres `wide` to each side, `tall` from the ground up."""
    W,H=w*ss,h*ss;zb=np.full((H,W),-1e9,'f4');rgb=np.zeros((H,W,3),'f4');more=np.zeros((H,W,2),'f4')
    right=np.array([np.cos(yaw),0,-np.sin(yaw)]);to=np.array([np.sin(yaw),0,np.cos(yaw)]);ah,aw=atlas.shape[:2]
    for k,(V,I) in enumerate((leaf,wood)):
        V=np.asarray(V,'f8');I=np.asarray(I).reshape(-1,3)
        P=V[:,:3];x=(P@right/wide*.5+.5)*W;y=(1-P[:,1]/tall)*H;z=P@to
        for t in I:
            X,Y=x[t],y[t];x0,x1=max(int(X.min()),0),min(int(X.max())+1,W);y0,y1=max(int(Y.min()),0),min(int(Y.max())+1,H)
            d=(Y[1]-Y[2])*(X[0]-X[2])+(X[2]-X[1])*(Y[0]-Y[2])
            if x0>=x1 or y0>=y1 or abs(d)<1e-9: continue
            gy,gx=np.mgrid[y0:y1,x0:x1]+.5
            a=((Y[1]-Y[2])*(gx-X[2])+(X[2]-X[1])*(gy-Y[2]))/d;b=((Y[2]-Y[0])*(gx-X[2])+(X[0]-X[2])*(gy-Y[2]))/d;c=1-a-b
            zz=a*z[t[0]]+b*z[t[1]]+c*z[t[2]];ok=(a>=0)&(b>=0)&(c>=0)&(zz>zb[y0:y1,x0:x1])
            if not ok.any(): continue
            q=np.stack([a[ok],b[ok],c[ok]],1)@V[t]
            if k==0:
                s=atlas[np.clip((q[:,7]*ah).astype(int),0,ah-1),np.clip((q[:,6]*aw).astype(int),0,aw-1)];g=card(s[:,3])
                down,along=np.nonzero(ok);ok=np.zeros_like(ok);ok[down[g],along[g]]=True;col=s[g,:3];mo=np.stack([q[g,8],np.zeros(g.sum())],1);zq=(q[g,:3]@to)
            else: col=q[:,6:9]**(1/2.2);mo=np.stack([np.full(len(q),.75),np.ones(len(q))],1);zq=q[:,:3]@to
            zb[y0:y1,x0:x1][ok]=zq;rgb[y0:y1,x0:x1][ok]=col;more[y0:y1,x0:x1][ok]=mo
    a=(zb>-1e8).astype('f4');sm=lambda x:cv2.resize(x*(a if x.ndim==2 else a[...,None]),(w,h),interpolation=cv2.INTER_AREA)
    al=cv2.resize(a,(w,h),interpolation=cv2.INTER_AREA);n=np.maximum(al,1e-4)
    # A leaf or the sky, as in the middle of the pixel. Half a leaf everywhere would be drawn as one solid pad.
    leaf_=.25*al+.75*a[ss//2::ss,ss//2::ss]
    if much: rgb=combed(rgb,zb,a,much,wide,ss).astype('f4')
    # averages are of light
    col=np.sqrt(sm(rgb**2)/n[...,None]);deep=np.clip(sm(np.where(a>0,zb,0)/wide)/n*.5+.5,0,1);mo=sm(more)/n[...,None]
    return np.dstack([col,leaf_]),np.dstack([deep,mo,al])
def sheet(leaf,wood,atlas,wide,tall,bleed,rows,much=0):
    """The colours with their alpha, and what else the shader wants to know at half the size; then half the width of a picture in metres."""
    w=max(int(round(rows*2*wide/tall/16)),6)*16;edge=4;A=[];B=[]
    # an edge of its own, so that sides don't run into each other when small
    wide*=w/(w-2*edge)
    for j in range(SIDES):
        c,d=side(leaf,wood,atlas,j*2*np.pi/SIDES,wide,tall,w,rows,much)
        A.append(bleed(c));B.append(cv2.resize(bleed(d)[...,:3],(w//2,rows//2),interpolation=cv2.INTER_AREA))
    lay=lambda t:np.vstack([np.hstack(t[i:i+4]) for i in range(0,SIDES,4)])
    return lay(A),lay(B),wide
def make(name,out,bleed):
    """Reads what the game reads, and writes the width of a picture into the .bin."""
    b=bytearray(open(f'{out}/{name}.bin','rb').read());at=28;parts=[]
    head=list(struct.unpack('<7f',b[:28]))
    for _ in range(2):
        n,m=struct.unpack('<2I',b[at:at+8]);at+=8
        V=np.frombuffer(b,'<f4',n*10,at).reshape(-1,10).copy();at+=n*40
        I=np.frombuffer(b,'<u2',m,at).copy();at+=m*2;parts.append((V,I))
    P=np.concatenate([p[0] for p in parts]);wide=np.hypot(P[:,0],P[:,2]).max()*1.01;tall=P[:,1].max()*1.01
    atlas=np.asarray(Image.open(f'{out}/{name}.webp').convert('RGBA')).astype('f4')/255
    A,B,wide=sheet(*parts,atlas,wide,tall,bleed,ROWS[name],STRANDS.get(name,0))
    u1=lambda a:Image.fromarray((np.clip(a,0,1)*255+.5).astype('u1'))
    u1(A).save(f'{out}/{name}-far.webp',quality=55,alpha_quality=60,method=6,exact=True)
    u1(B).save(f'{out}/{name}-deep.webp',quality=80,method=6)
    head[1:3]=wide,tall;b[:28]=struct.pack('<7f',*head);open(f'{out}/{name}.bin','wb').write(b);return A,wide,tall
if __name__=='__main__':
    from bake import bleed
    make(sys.argv[1],sys.argv[2],bleed)
