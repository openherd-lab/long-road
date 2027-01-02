"""ready.py NAME PACK.glb OUT: a tree that somebody made for games, as plant.py would have written it:
NAME.webp, .bin, -far.webp and -deep.webp. Trees from one pack share their photograph: fir's is also fir2's and
young's, so throw the others' NAME.webp away."""
import io,json,os,struct,sys;sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
import numpy as np
from PIL import Image
import far
from bake import bleed
from fine import boughs,needles
from scan import fewer
import twigs,pines
# NAME: (what the leaves' and the wood's meshes are called, at most so many triangles of each)
TREES=dict(birch=('grown','',0,0),birch2=('grown','',0,0),
 fir=('Christmas tree_2_LOD1_Brunches_Mat_0','Christmas tree_2_LOD1_Bark_Mat_0',3000,500),
 fir2=('Christmas tree_6_LOD1_Brunches_Mat_0','Christmas tree_6_LOD1_Bark_Mat_0',3200,500),
 shrub=('Bush_big_002_LOD1_Brunch_material_0','Bush_big_002_LOD1_Bark_material_0',715,300),
 pine=('grown','',0,0),pine2=('grown','',0,0),
 young=('Christmas tree_5_LOD2_Brunches_Mat_0','Christmas tree_5_LOD2_Bark_Mat_0',1100,112))
name,pack,out=sys.argv[1:4];leaves,wood,many,more=TREES[name]
b=open(pack,'rb').read();n=struct.unpack('<I',b[12:16])[0];g=json.loads(b[20:20+n]);B=b[28+n:]
def acc(i):
    a=g['accessors'][i];v=g['bufferViews'][a['bufferView']];t=np.dtype({5126:'<f4',5125:'<u4',5123:'<u2',5121:'u1'}[a['componentType']]);k={'SCALAR':1,'VEC2':2,'VEC3':3}[a['type']]
    o=v.get('byteOffset',0)+a.get('byteOffset',0);s=v.get('byteStride',k*t.itemsize)
    return np.stack([np.frombuffer(B,t,a['count'],o+c*t.itemsize) if s==k*t.itemsize and 0 else np.ndarray(a['count'],t,B,o+c*t.itemsize,(s,)) for c in range(k)],1)
def local(d):
    if 'matrix' in d: return np.array(d['matrix'],'f8').reshape(4,4).T
    x,y,z,w=d.get('rotation',[0,0,0,1]);M=np.eye(4);M[:3,:3]=np.array([[1-2*(y*y+z*z),2*(x*y-z*w),2*(x*z+y*w)],[2*(x*y+z*w),1-2*(x*x+z*z),2*(y*z-x*w)],[2*(x*z-y*w),2*(y*z+x*w),1-2*(x*x+y*y)]])*np.array(d.get('scale',[1,1,1]));M[:3,3]=d.get('translation',[0,0,0]);return M
found={}
def grown(m):
    """A tree of webgpu-trees: one mesh, its parts told apart by what they're made of. The wood takes each part's colour."""
    parts=[(g['materials'][p['material']],[acc(p['attributes'][a]).astype('f4') for a in('POSITION','NORMAL','TEXCOORD_0')],acc(p['indices']).ravel().astype('u4')) for p in m['primitives']]
    (lm,(P,N,T),I),=[x for x in parts if x[0]['name'] in('Boughs','Leaves')];woods=[x for x in parts if x[0]['name'].startswith('Bark')]
    at=np.cumsum([0]+[len(x[1][0]) for x in woods]);Q,QN,QT=(np.concatenate([x[1][k] for x in woods]) for k in range(3))
    tone=[((np.asarray(picture(x[0]).convert('RGB'),'f4')/255)**2.2).mean((0,1)) for x in woods]
    tone=[t.mean()+(t-t.mean())*.72 for t in tone]
    return (P,N,T,I,lm),(Q,QN,QT,np.concatenate([x[2]+o for x,o in zip(woods,at)]).astype('u4'),woods[0][0]),np.concatenate([np.tile(t,(len(x[1][0]),1)) for t,x in zip(tone,woods)])
def walk(i,M):
    d=g['nodes'][i];M=M@local(d)
    if 'mesh' in d and g['meshes'][d['mesh']]['name'] in(leaves,wood):
        m=g['meshes'][d['mesh']];p=m['primitives'][0];A=p['attributes'];R=M[:3,:3];nn=acc(A['NORMAL'])@np.linalg.inv(R)
        found[m['name']]=(acc(A['POSITION'])@R.T+M[:3,3],nn/np.linalg.norm(nn,axis=1,keepdims=True).clip(1e-9),acc(A['TEXCOORD_0']).astype('f4'),acc(p['indices']).ravel().astype('u4'),g['materials'][p['material']])
    for c in d.get('children',[]): walk(c,M)
def picture(m):
    t=m.get('pbrMetallicRoughness',{}).get('baseColorTexture') or m['extensions']['KHR_materials_pbrSpecularGlossiness']['diffuseTexture']
    v=g['bufferViews'][g['images'][g['textures'][t['index']]['source']]['bufferView']];o=v.get('byteOffset',0);return Image.open(io.BytesIO(B[o:o+v['byteLength']]))
tone=None
if leaves=='grown': (P,N,T,I,lm),(Q,QN,QT,J,wm),tone=grown(g['meshes'][0])
else:
    for i in g['scenes'][0]['nodes']: walk(i,np.eye(4))
    (P,N,T,I,lm),(Q,QN,QT,J,wm)=found[leaves],found[wood]
if leaves=='grown':
    # each bough is there twice, a front and a back a hair apart; the game draws both sides of one
    front=np.arange(len(P)).reshape(-1,2,4)[:,0];assert len(I)==len(P)*3//2 and np.allclose(P[front],P[front+4],atol=.003)
    N=(N[front]+N[front+4]).reshape(-1,3);N/=np.linalg.norm(N,axis=1,keepdims=True);P,T=P[front.ravel()],T[front.ravel()];I=(np.arange(len(P)//4)[:,None]*4+[0,1,2,0,2,3]).ravel().astype('u4')
foot=Q[Q[:,1]<Q[:,1].min()+.3].mean(0)*[1,0,1]+[0,Q[:,1].min(),0];P=(P-foot).astype('f4');Q=(Q-foot).astype('f4');H=P[:,1].max();print(name,'tall',H,'uv',T.min(0),T.max(0))
if tone is None: I=fewer(P,N.astype('f4'),T,I,many,True);J=fewer(Q,QN.astype('f4'),QT,J,more,False)
if name.startswith('birch'):
    I=twigs.company(P,I);V,VN,VI,joints=twigs.grow(P[I.reshape(-1,6)[:,[0,1,2,5]]].reshape(-1,3),Q);P,N,T,I=twigs.hung(P,N,T,I,joints,name);print('twigs',len(VI)//18,'leaves',len(I)//6)
    J=np.concatenate([J,VI+len(Q)]).astype('u4');tone=np.vstack([tone,np.tile(tone[Q[:,1].argmax()]*.22,(len(V),1))]);QT=np.vstack([QT,np.zeros((len(V),2),'f4')]);Q=np.vstack([Q,V]).astype('f4');QN=np.vstack([QN,VN]).astype('f4')
if name=='pine2':
    push=pines.bent(Q,J);P[:,[0,2]]+=push(P[:,1]);Q[:,[0,2]]+=push(Q[:,1]);I=pines.opened(P,I)
    edges=Q[J.reshape(-1,3)];wood=np.concatenate([edges[:,0]*(1-t)+edges[:,1]*t for t in(0,.33,.67)]);many=len(I);I=twigs.joined(P,I,wood,.35);print('loose',(many-len(I))//6,'of',many//6)
    P,N,T,I=pines.tufted(P,N,T,I,np.asarray(picture(lm).convert('RGBA'))[...,3]/255)
if name in('fir','fir2'):
    # the game makes them nearly twice as tall, and a trunk would grow as thick as an oak's
    for y in np.arange(0,H,.25):
        ring=(Q[:,1]>=y-.5)&(Q[:,1]<y+.75);core=ring&(np.hypot(Q[:,0],Q[:,2])<.6)
        if not core.any(): continue
        mid=np.median(Q[core][:,[0,2]],0);here=core&(Q[:,1]>=y)&(Q[:,1]<y+.25);Q[np.ix_(here,[0,2])]=mid+(Q[np.ix_(here,[0,2])]-mid)*.58
# only the part of the photograph its leaves use
low=np.floor(T.min(0));T=T-low;lo,hi=T[I].min(0),T[I].max(0);im=picture(lm).convert('RGBA');w,h=im.size;box=[int(lo[0]*w),int(lo[1]*h),int(np.ceil(hi[0]*w)),int(np.ceil(hi[1]*h))]
T=(T-np.array(box[:2])/[w,h])/(np.array([box[2]-box[0],box[3]-box[1]])/[w,h]);firs=name in('fir','fir2','young')
a=np.asarray(im.crop(box).resize((1536,1536) if firs else (2048,2048) if name.startswith("pine") else (1024,1024) if leaves=="grown" else (768,768),Image.LANCZOS),'f4')/255
if firs: a=boughs(a)
if name.startswith('pine'): a=needles(a,bold=2 if name=='pine2' else 1.6);a[...,:3]*=[.86,.92,.98] # bluer than a fir
# an evening's green, not a toy's
if name in('fir','fir2','young'): a[...,:3]*=[1.14,.97,.74];grey=a[...,:3].mean(2,keepdims=True);a[...,:3]=(grey+(a[...,:3]-grey)*.62)*[.85,.98,.925]
if name.startswith('birch'): grey=a[...,:3].mean(2,keepdims=True);a[...,:3]=(grey+(a[...,:3]-grey)*.70)*[.86,.91,.89]
if name.startswith('birch'):
    # no lighter than the woods round it, and some leaves darker than others, or its crown is one flat green
    c=a[...,:3];grey=c.mean(2,keepdims=True);green=np.clip((c[...,1:2]-np.maximum(c[...,:1],c[...,2:3]*1.15)-.01)/.05,0,1);mid=grey[(a[...,3]>.5)&(green[...,0]>.5)].mean()
    a[...,:3]=c*(1-green)+(grey+(c-grey)*.82)*[.81,.87,.84]*np.clip(1+.55*(grey/mid-1),.5,1.6)*green
Image.fromarray((np.clip(bleed(a),0,1)*255+.5).astype('u1')).save(f'{out}/{name}.webp',quality=64,alpha_quality=50,method=6,exact=True)
ctr=np.array([0,np.percentile(P[:,1],40),0]);rr=np.percentile(np.abs(P-ctr),97,axis=0);rr[[0,2]]=rr[[0,2]].mean();rad=np.abs(P[:,[0,2]]).max()
def rows(P,idx,rest):
    used,i=np.unique(idx,return_inverse=True);return rest(used),i.ravel()
def leaf(k):
    q=(P[k]-ctr)/rr;d=np.linalg.norm(q,axis=1,keepdims=True);n=q/(d+1e-6)*.8+[0,.35,0];n/=np.linalg.norm(n,axis=1,keepdims=True)
    if tone is not None: n=n*.4+N[k]*.6;n/=np.linalg.norm(n,axis=1,keepdims=True)
    ao=np.clip(.28+.72*((d/1.15)**1.6)*(.75+.25*np.clip(q[:,1:2]+.4,0,1)),.2,1);sway=.15+.85*np.clip(np.linalg.norm(P[k][:,[0,2]],axis=1,keepdims=True)/rad,0,1)*P[k][:,1:2]/H
    return np.hstack([P[k],n,T[k],ao,sway])
bark=np.asarray(picture(wm).convert('RGB').resize((512,512),Image.LANCZOS),'f4')/255
# the game lays the bark's photograph over it (NAME-bark.webp, see bark.py), so here it has only its average
def stem(k): return np.hstack([Q[k],QN[k],(np.tile((bark**2.2).mean((0,1)),(len(k),1)) if tone is None else tone[k])*.8,.12*Q[k][:,1:2]/H])
Image.fromarray((bark*255+.5).astype('u1')).save(f'{out}/{name}-raw.png')
with open(f'{out}/{name}.bin','wb') as f:
    f.write(struct.pack('<7f',H,0,0,ctr[1],rr[0],rr[1],rad))
    for V,i in(rows(P,I,leaf),rows(Q,J,stem)): f.write(struct.pack('<2I',len(V),len(i))+V.astype('<f4').tobytes()+i.astype('<u2').tobytes())
far.ROWS.setdefault(name,448);A,wide,tall=far.make(name,out,bleed);print('leaf tris',len(I)//3,'wood tris',len(J)//3)
h=A.shape[0]//4;w=A.shape[1]//4;p=A[:h,:w*3];p=p[...,:3]*p[...,3:]+np.array([.75,.8,.9])*(1-p[...,3:]);Image.fromarray((np.clip(p,0,1)*255).astype('u1')).save(f'/tmp/raven/trees/{name}-cmp.png')
