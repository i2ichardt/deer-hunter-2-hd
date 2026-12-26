"""Makes the sounds of the new version: python sounds.py ART GAME

ART is the folder with the recordings `raw/NAME.*.mp3`, made with ElevenLabs from the texts in
sound-list.json. GAME is a copy of the original Deer Hunter II: only how loud and how long its
sounds are is measured, so that ours fit in their place. Nothing of them is copied. Needs numpy,
scipy and soundfile."""

import glob
import json
import os
import pathlib
import re
import sys
from math import gcd

import numpy as np
import soundfile as sf
from scipy.signal import resample_poly

ART, O = sys.argv[1], sys.argv[2] + "/Sound"
A = str(pathlib.Path(__file__).resolve().parents[2] / "assets")
LIST = json.loads((pathlib.Path(__file__).parent / "sound-list.json").read_text())
R = 44100
os.makedirs(A + "/sounds", exist_ok=True)


def mono(p):
    x,r=sf.read(p,dtype='float64',always_2d=True); x=x.mean(1)
    if r!=R:
        g=gcd(r,R); x=resample_poly(x,R//g,r//g)
    return x-x.mean() if len(x) else x
def level(x):
    """rms of the loudest 0.3 s"""
    n=min(len(x),int(.3*R))
    if n==0: return 0
    c=np.concatenate([[0],np.cumsum(x*x)]); return float(np.sqrt((c[n:]-c[:-n]).max()/n))
def trim(x,db=-42,pre=.01,post=.12):
    e=np.abs(x); t=e.max()*10**(db/20); i=np.nonzero(e>t)[0]
    if len(i)==0: return x
    return x[max(0,i[0]-int(pre*R)):min(len(x),i[-1]+int(post*R))]
def fade(x,a=.004,b=.06):
    x=x.copy(); a=int(a*R); b=min(int(b*R),len(x)//2); x[:a]*=np.linspace(0,1,a); x[-b:]*=np.linspace(1,0,b); return x
def tone(parts,length):
    t=np.arange(int(length*R))/R; x=np.zeros_like(t)
    for at,f,a,d in parts:
        u=np.clip(t-at,0,None); x+=(t>=at)*a*np.sin(2*np.pi*f*u)*np.exp(-u/d)*np.clip(u/.002,0,1)
    return x
rng=np.random.default_rng(5)
def knock(f,d,noise,length=.16):
    """a small wooden knock"""
    x=tone([(0,f,1,d),(0,f*2.76,.45,d*.5),(0,f*5.4,.2,d*.25)],length); n=rng.standard_normal(len(x))*np.exp(-np.arange(len(x))/R/.004)*noise
    return x+n
made={'mi snd mouseover':knock(620,.018,.15,.09),'mi snd click':knock(330,.035,.5,.18),
 'mi snd confirm':np.concatenate([knock(392,.05,.3,.1),knock(587,.07,.3,.25)]),
 'mi snd add':np.concatenate([knock(260,.04,.6,.07),knock(440,.06,.3,.2)]),
 'mi snd delete':np.concatenate([knock(440,.04,.3,.07),knock(210,.07,.6,.25)]),
 'mi snd attention':tone([(0,880,1,.25),(0,1760,.3,.12),(.16,1109,1,.35),(.16,2218,.3,.15)],.9),
 'os snd beep':tone([(0,1865,1,9)],.12),'os snd breath in':np.zeros(int(.05*R))}
loops={n for n,v in LIST.items() if v.get('loop')}
cat=[(name,[f+'.wav']) for f,v in LIST.items() for name in v['names']]
def source(stem):
    if stem in made: return made[stem],'made'
    c=sorted(glob.glob(ART+'/raw/'+glob.escape(stem)+'.*.mp3'))
    return (mono(c[0]),'raw') if c else (None,None)
OUT=22050
def loudest(x,n):
    if len(x)<=n: return 0
    c=np.concatenate([[0],np.cumsum(x*x)]); return int((c[n:]-c[:-n]).argmax())
def single(x,length):
    """the first clear event of a recording that may hold several"""
    n=int(length*R)
    if len(x)<=n: return x
    w=int(.01*R); e=np.convolve(x*x,np.ones(w)/w,'same')
    i=np.nonzero(e>e.max()*.12)[0][0]; x=x[max(0,i-int(.02*R)):][:n]
    return fade(x,.003,length*.35)
def loud(x,target):
    """as loud as wanted, with the peaks squeezed smoothly instead of cut"""
    if not np.abs(x).max(): return x
    lo,hi=0.,40/np.abs(x).max(); f=lambda g:np.tanh(x*g/.95)*.95
    hi=min(hi,3.5*.95/np.abs(x).max())
    if level(f(hi))<=target: return f(hi)
    for _ in range(30):
        m=(lo+hi)/2
        if level(f(m))<target: lo=m
        else: hi=m
    return f(lo)
done={};miss=[];rep=[]
for n,files in cat:
    for f in files:
        stem=f[:-4].strip()
        if stem in done or stem in miss: continue
        x,k=source(stem)
        if x is None: miss.append(stem); continue
        o=O+'/'+f; ol=0;od=0
        if os.path.exists(o):
            y=mono(o); ol=level(y); od=len(y)/R
        loop=stem in loops
        if loop and stem.startswith('an '):
            m=int(min(max(od,.6),2.2)*R); i=min(loudest(x,m),max(0,len(x)-m)); x=fade(x[i:i+m],.04,.06)
        elif loop:
            m=min(len(x)-int(.5*R),14*R); c=int(.5*R); b=x[m:m+c]; x=x[:m].copy(); u=np.sqrt(np.linspace(0,1,c)); x[:c]=x[:c]*u+b*u[::-1]
        elif k=='raw':
            x=trim(x)
            if (stem=='as snd fox run' or not stem.startswith(('vo ','as '))) and od:
                gun='fire' in stem and not any(w in stem for w in('compound','recurve','crossbow'))
                most=min(max(od*1.3,1.6),2.6) if gun else max(od*1.4,.35)
                x=single(x,most) if len(x)/R>most else x
            x=fade(x,.004,.6 if stem.startswith('ws ') and 'fire' in stem and len(x)>R else .06)
        x=loud(x,min(max(ol,.02),.45) if ol else .15)
        if R!=OUT: x=resample_poly(x,1,R//OUT)
        name=re.sub(r'[^a-z0-9]+','-',stem.lower()).strip('-')+'.wav'
        sf.write(A+'/sounds/'+name,np.clip(x,-1,1),OUT,subtype='PCM_16'); done[stem]=name
        z=np.repeat(x,R//OUT); rep.append((stem,round(od,2),round(len(x)/OUT,2),round(ol,3),round(level(z),3),'loop' if loop else k))
# Names are the original's, so that the game finds its sounds; how often and how far is ours.
kinds={'InterfaceSounds':1,'WeaponSounds':2,'OtherSounds':2,'DeerSounds':3,'VoiceOvers':4}
often={'Bird':(35,40),'Hawk':(30,70),'Flycatcher':(30,50),'Skylark':(30,50),'Robin':(30,50),'Nightingale':(30,60),'Eagle':(25,90),'Goose':(20,120),'Chipmunk':(30,60),'Cricket':(40,30),'Insect':(35,45),'Animal':(20,120),'Bullfrog':(30,50),'Fox':(15,150),'Coyote':(15,180),'OtherHunter':(10,240),'Distant':(10,300)}
sounds={}
for n,files in cat:
    stem=files[0][:-4].strip()
    if stem not in done: continue
    v={'files':[done[stem]]}; g=n.split('-')[0]; k=kinds.get(g,0)
    if k: v['kind']=k
    if k==3: v['near'],v['far']=(40.,600.) if 'Snort' in n else (15.,600.)
    else: v['near'],v['far']=1.,10000.
    if k==0:
        v['chance'],v['every']=next((o for w,o in often.items() if w in n),(20,100))
    sounds[n]=v
import critter_sounds
sounds.update(critter_sounds.make())
open(A+'/sounds.json','w',newline='\n').write('{\n'+',\n'.join(f'  {json.dumps(n)}: {json.dumps(v)}' for n,v in sorted(sounds.items()))+'\n}\n')
print('missing',miss,len(done),len(sounds))
for r in rep:
    if r[1] and (r[2]>r[1]*1.8 or r[2]<r[1]*.4) or r[4]<r[3]*.7 or r[5]=='loop': print(r)
