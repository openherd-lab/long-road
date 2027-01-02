"""steps.py RAW.bin OUT.bin: a plant's model as the game loads it, a third as large to download as ready.py and plant.py
write it. `--back` first turns one of the game's into a raw one, which is what far.py reads.
Corners come in the order their triangles use them, as whole numbers, and of each only how far it is from the one before."""
import struct,sys,numpy as np
# How fine: position to a third of a millimetre, a place on the picture to a sixteenth of a pixel.
MOST=np.array([65535]*3+[255]*3+[65535]*2+[255]*2)
def folded(d,most):
    """Small steps up or down as small numbers from 0: 0, -1, 1, -2, 2 and so on."""
    w=most+1;d=d%w;return np.where(d>=w//2,(w-d)*2-1,d*2).astype('<u2')
def planes(x,wide): return (x&255).astype('u1').tobytes()+((x>>8).astype('u1').tobytes() if wide else b'')
def small(b):
    out=b[:28];at=28
    for _ in range(2):
        n,m=struct.unpack('<2I',b[at:at+8]);V=np.frombuffer(b,'<f4',n*10,at+8).reshape(-1,10);I=np.frombuffer(b,'<u2',m,at+8+n*40);at+=8+n*40+m*2
        used,first=np.unique(I,return_index=True);order=used[np.argsort(first)];new=np.zeros(n,int);new[order]=np.arange(len(order));V=V[order];I=new[I]
        lo,hi=V.min(0),V.max(0);q=np.round((V-lo)/np.maximum(hi-lo,1e-9)*MOST).astype('i8');d=np.diff(q,axis=0,prepend=0)
        newest=np.maximum.accumulate(np.concatenate([[-1],I]))[:-1]+1
        out+=struct.pack('<2I',len(V),m)+np.array([lo,hi],'<f4').tobytes()+b''.join(planes(folded(d[:,c],MOST[c]),MOST[c]>255) for c in range(10))+planes((newest-I).astype('<u2'),True)
    return out
def raw(b):
    out=b[:28];at=28
    def take(n,wide):
        nonlocal at;x=np.frombuffer(b,'u1',n,at).astype('i8');at+=n
        if wide: x=x+(np.frombuffer(b,'u1',n,at).astype('i8')<<8);at+=n
        return x
    for _ in range(2):
        n,m=struct.unpack('<2I',b[at:at+8]);lo,hi=np.frombuffer(b,'<f4',20,at+8).reshape(2,10);at+=88;cols=[]
        for c in range(10): x=take(n,MOST[c]>255);cols.append(np.cumsum(np.where(x&1,-(x+1)//2,x//2))%(MOST[c]+1))
        V=lo+np.stack(cols,1)/MOST*(hi-lo);back=take(m,True);I=np.zeros(m,int);newest=0
        for k in range(m): I[k]=newest-back[k];newest=max(newest,I[k]+1)
        out+=struct.pack('<2I',n,m)+V.astype('<f4').tobytes()+I.astype('<u2').tobytes()
    return out
if __name__=='__main__':
    back=sys.argv[1]=='--back';a,o=sys.argv[-2:];b=open(a,'rb').read();open(o,'wb').write(raw(b) if back else small(b))
