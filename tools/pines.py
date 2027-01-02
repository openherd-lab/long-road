"""pines: what an old pine of webgpu-trees needs before it's drawn. Its trunk leans and turns in one long curve and not
in a sharp bend, there are gaps to see the sky through, and its boughs end in tufts of needles."""
import numpy as np
BARE=11.5  # metres of trunk below the thick of the crown
HOLES,HOLE=5,.85  # gaps through the crown, and the radius of each, metres
TUFTS,LARGER=110,1.7  # single tufts at the edge, and how much larger than the same one in the picture
# Tufts that stand alone in the picture: left, top, right, bottom, and where the stem is, as parts of what is used of it.
ALONE=np.array([(207,8,266,85,213,82),(48,62,97,112,90,106),(620,55,668,88,664,86),(105,352,135,405,122,352),(355,838,395,868,371,838)])/1024

def bent(Q,J):
    """How far to push everything aside at each height, as a function of it: x and z."""
    e=Q[J.reshape(-1,3)];all_=np.concatenate([e[:,a]*(1-t)+e[:,b]*t for a,b in((0,1),(1,2),(2,0)) for t in np.arange(0,1,.1)])
    up=np.arange(0,BARE+.01,.25);mid=np.zeros(2);line=[]
    for y in up:
        s=all_[abs(all_[:,1]-y)<.3][:,[0,2]];s=s[np.hypot(*(s-mid).T)<.75]
        if len(s): mid=(s.min(0)+s.max(0))/2
        line.append(mid)
    line=np.array(line);t=up/BARE;A=np.stack([t,t*t,t**3],1);soft=A@np.linalg.lstsq(A,line-line[0],rcond=None)[0]+line[0];push=soft-line
    push=np.stack([np.convolve(np.pad(push[:,k],2,'edge'),np.ones(5)/5,'valid') for k in(0,1)],1)
    return lambda y: np.stack([np.interp(y,up,push[:,k]) for k in(0,1)],1)

def opened(P,I,seed=5):
    """The triangles without the sprays in a few places, one above the other, so that light comes through."""
    dice=np.random.default_rng(seed);c=P[I.reshape(-1,6)[:,[0,1,2,5]]].mean(1)[:,[0,2]];mid=c.mean(0);wide=np.percentile(np.hypot(*(c-mid).T),90);stay=np.ones(len(c),bool)
    for k in range(HOLES):
        way=(k+dice.uniform(-.25,.25))*2*np.pi/HOLES;at=mid+np.array([np.cos(way),np.sin(way)])*wide*dice.uniform(.35,.75);stay&=np.hypot(*(c-at).T)>HOLE
    return I.reshape(-1,6)[stay].ravel()

def tufted(P,N,T,I,alpha,seed=9):
    """With single tufts where the crown ends, each pointing away from what's behind it. `alpha`: the picture's, 0 to 1."""
    dice=np.random.default_rng(seed);at=I.reshape(-1,6)[:,[0,1,2,5]];C,t=P[at],T[at];lo,hi=T[I].min(0),T[I].max(0);h,w=alpha.shape
    u,v=[x.ravel()[:,None] for x in np.meshgrid(np.linspace(.04,.96,9),np.linspace(.04,.96,9))]
    def over(F): return (F[:,None,0]*(1-u)*(1-v)+F[:,None,1]*u*(1-v)+F[:,None,2]*u*v+F[:,None,3]*(1-u)*v).reshape(-1,F.shape[2])
    p,q=over(C),over(t);p=p[alpha[(q[:,1]*h).astype(int).clip(0,h-1),(q[:,0]*w).astype(int).clip(0,w-1)]>.6]
    p=p[dice.permutation(len(p))[:9000]];far=np.array([np.linalg.norm(p-x,axis=1) for x in p]);crowd=(far<.9).sum(1);ends=[]
    for i in np.argsort(crowd):
        if all(far[i,j]>.45 for j in ends): ends.append(i)
        if len(ends)==TUFTS: break
    metres=np.median(np.linalg.norm(C[:,1]-C[:,0],axis=1)/np.linalg.norm(t[:,1]-t[:,0],axis=1));new=[]
    for i in ends:
        away=p[i]-p[far[i]<1.1].mean(0)+[0,.12,0];away/=np.linalg.norm(away)+1e-6
        x,y,X,Y,sx,sy=ALONE[dice.integers(len(ALONE))];f=np.array([[x,y],[x,Y],[X,Y],[X,y]]);off=(f-[sx,sy])*(hi-lo)*metres*LARGER*dice.uniform(.8,1.2)
        along=np.array([(x+X)/2-sx,(y+Y)/2-sy])*(hi-lo);along/=np.linalg.norm(along);side=np.cross(away,dice.normal(0,1,3));side/=np.linalg.norm(side)
        V=p[i]-away*.06+(off@along)[:,None]*away+(off@[-along[1],along[0]])[:,None]*side
        new.append((V,np.tile(away*.6+[0,.6,0],(4,1)),lo+f*(hi-lo)))
    P,N,T=[np.concatenate([old[at].reshape(-1,old.shape[1])]+[x[k] for x in new]).astype('f4') for k,old in enumerate((P,N,T))]
    return P,N,T,(np.arange(len(P)//4)[:,None]*4+[0,1,2,0,2,3]).ravel().astype('u4')
