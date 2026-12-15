"""Rebuild engine loops with Python, SciPy, NumPy and ffmpeg.
Place originals (identified in engine-credits.txt) in the working directory.
Run python3 bake.py /path/to/engines.wav. Input times are seconds.
"""
import numpy as np
from scipy import signal, ndimage
from scipy.io import wavfile
import subprocess,sys

# source, centre, dominant spectral line, corresponding firing frequency.
# Four driven anchors followed by two lower-load/coast anchors.
idle=('idle',.43,42,42)
low=('s3',1.64,81,81)
burble=('sti',27,162,108)
flat=('sti',231,93,93)
classic=('hf',.82,128,128)
lift=('hf',8.26,149,149)
boxer=('wrx',1.03,54,54)
groups=[
(4,[idle,classic,('hf',2.4,151,151),('hf',4.76,221,221),('hf',.97,130,130),lift]),
(4,[idle,low,('evo',80,318,159),('evo',36.15,231,231),('evo',58.2,246,123),('evo',73.6,172,172)]),
(4,[boxer,flat,('sti',283.7,152,152),('sti',345.4,206,206),burble,('sti',355.7,179,179)]),
(6,[idle,('v6',154,108,108),('v6',76.25,214,214),('v6',74.1,266,266),('v6',124,159,159),('v6',93,221,221)]),
(6,[idle,('gt',121,168,168),('gt',127,209,209),('gt',35.3,338,338),('gt',122.9,173,173),('gt',31.6,313,313)]),
(5,[('rs',337.75,39,39),('rs',81,117,117),('rs',51,166,166),('rs',230.6,264,264),('rs',412,134,134),('rs',324.5,212,212)]),
(4,[idle,low,('s3',32,142,142),('s3',6,166,166),('s3',16,244,122),('s3',51,149,149)])
]
rate=24000
length=19200
def segment(name,mid):
 path=name+('.wav' if name=='idle' else '.ogg')
 start=max(0,mid-1.6)
 raw=subprocess.check_output(['ffmpeg','-v','error','-ss',str(start),'-i',path,'-t','3.2','-ar',str(rate),'-ac','1','-f','f32le','-'])
 return np.frombuffer(raw,'<f4').astype(float),int((mid-start)*rate)

def loop(clip,rpm,cyl):
 name,mid,line,base=clip
 y,centre=segment(name,mid)
 # Follow the dominant engine order, removing drift from each short sweep.
 y=signal.sosfiltfilt(signal.butter(3,[max(29,base*.42),9100],fs=rate,btype='bandpass',output='sos'),y)
 width=round(rate*max(.093,8/line))
 frames=np.arange(width,len(y)-width,240)
 freq=np.arange(round(line*.83*4),round(line*1.17*4))*.25
 window=np.hanning(2*width)
 peaks=[]
 for t in frames:
  z=np.abs(np.fft.rfft(window*y[t-width:t+width:1],n=rate*4))
  peaks.append(freq[np.argmax(z[np.rint(freq*4).astype(int)]*np.exp(-15*(freq/line-1)**2))])
 track=np.interp(np.arange(len(y)),frames,ndimage.gaussian_filter1d(peaks,2.4))*base/line
 ref=rpm*cyl/120
 phase=np.cumsum(track/ref)
 # Crossfade a matched number of combustion cycles across the seam.
 extra=2600
 pos=np.arange(length+extra)-(length+extra)/2+phase[centre]
 if pos[0]<phase[0] or pos[-1]>phase[-1]:
  y=np.tile(y,3);phase=np.cumsum(np.tile(track/ref,3));pos+=phase[len(track)-1]
 y=np.interp(pos,phase,y)
 blend=np.sin(np.linspace(0,np.pi/2,extra))**2
 y[:extra]=blend*y[:extra]+(1-blend)*y[length:]
 y=y[:length]
 # Remove rumble and tame narrow resonances from camera microphones.
 spec=np.fft.rfft(y)
 f=np.fft.rfftfreq(length,1/rate)
 spec *= (0.54+np.minimum(1.05,f/850))*np.minimum(1,f/58)**2
 limit=np.linalg.norm(spec)*.31
 spec*=np.minimum(1,limit/np.maximum(np.abs(spec),1e-8))
 y=np.fft.irfft(spec)
 y/=np.sqrt(1e-8+ndimage.gaussian_filter1d((y*y).reshape(-1,240).mean(axis=1),5,mode='wrap').repeat(240))
 # Align the firing order of adjacent loops for rpm crossfades.
 offset=round(np.angle(np.fft.rfft(y)[round(.8*ref)])*rate/(2*np.pi*ref))
 y=np.roll(y,offset)
 y=np.tanh(y*.215)
 return np.round(y*32767).astype('<i2')

# Order matches physics::CARS. Donor families: inline-4, turbo-4, flat-4,
# V6, flat-6, inline-5, modern turbo-4. Keep each donor's cylinder order.
# Primary, secondary, share, exhaust resonance (Hz), intake (Hz), top end
# tilt (dB), overrun attenuation (dB), short exhaust reflection (ms).
profiles = [
 (3,3,0,  191,1040, 3.2,-4,4.7),  # Dart
 (1,0,.24,134, 690,-1.0,-6,6.1),  # Ember
 (2,2,0,   97, 470,-2.0,-3,8.9),  # Gale
 (1,6,.45,168, 840, 0.6,-5,5.3),  # Arc
 (4,3,.18,228,1240, 2.8,-3,4.2),  # Dune
 (0,1,.25,149, 512,-1.5,-4,7.3),  # Summit
 (0,6,.19,220,1450, 4.0,-3,4.1),  # North
 (5,5,0,  155, 830, 1.4,-2,6.6),  # Storm
 (1,0,.47,188, 960, 1.8,-5,4.6),  # Spark
 (0,1,.51,210,1640, 3.4,-2,5.5),  # Cyclone
 (1,6,.32,118, 565, 1.6,-4,7.8),  # Frost
 (3,3,0,  130, 620,-1.5,-2,7.9),  # Stone
 (6,1,.14,207,1180, 2.4,-6,4.9),  # Blaze
 (1,6,.60,157,1070, 0.0,-4,5.9),  # Wave
 (6,0,.34,146, 735, 1.6,-3,6.7),  # Night
 (6,1,.43,126, 590,-1.7,-6,8.1),  # Sprig
 (1,0,.35,204, 820, 0.6,-5,5.4),  # Ruby
 (6,0,.21,162, 900,-0.8,-7,4.3),  # Azure
 (1,6,.22,181,1250, 2.1,-3,6.9),  # Ember IX
 (2,2,0,  140, 805, 2.6,-5,5.1),  # Gale 06
 (6,1,.33,173, 655, 1.3,-4,7.1),  # Flow
 (0,6,.46,132,1110, 1.9,-4,5.6),  # Arrow
 (6,0,.48,196, 765,-1.6,-6,4.6),  # Surge
 (1,6,.48,111, 950,-0.4,-3,7.4),  # Pine
 (0,0,0,  244,1730, 4.3,-2,3.8),  # Memo, high-revving induction
 (4,3,.36,126, 688,-2.8,-5,8.6),  # Sahara, muted turbo flat six
]

# Keep the measured cylinder orders phase locked. Stretch only the
# non-periodic component (exhaust turbulence, induction and road bed).
# The result wraps after 2.4s without a repeated 800ms gain envelope.
def extend(spectrum, rpm, cylinders, rng):
 f=np.fft.rfftfreq(length,1/rate)
 order=rpm*cylinders/120
 # Include half orders on uneven and boxer exhausts.
 locked=np.abs(f-order*.5*np.rint(f/(order*.5)))<.1
 locked[0]=False
 bed=spectrum.copy()
 bed[locked]=0
 # Resample the residual power on the longer frequency grid.
 n=3*length
 hz=np.fft.rfftfreq(n,1/rate)
 power=ndimage.gaussian_filter1d(abs(bed)**2,2.4)
 amp=np.sqrt(3*np.interp(hz,f,power))
 phase=rng.uniform(-np.pi,np.pi,len(hz))
 # Preserve some of the recorded irregularities without sweeping the
 # same loud microphone resonances past the listener on every rev.
 phase[::3]=np.angle(bed)
 out=amp*np.exp(1j*phase)
 out[::3][locked]=3*spectrum[locked]
 out[0]=0
 y=np.fft.irfft(out)
 # Smooth, circular gain correction avoids throbbing on sustained gas.
 envelope=ndimage.gaussian_filter1d((y*y).reshape(-1,120).mean(axis=1),10,mode='wrap')
 gain=np.interp(np.arange(n),np.arange(len(envelope))*120+60,envelope,period=n)
 return y/(.37*np.sqrt(np.mean(gain))+.63*np.sqrt(gain+1e-12))

def render_car(donors, profile):
 primary,secondary,mix,pipe,intake,tilt,coast,delay=profile
 assert groups[primary][0]==groups[secondary][0]
 rng=np.random.default_rng(719+pipe)
 f=np.fft.rfftfreq(length,1/rate)
 def band(centre,width):
  return np.exp(-.5*(np.log2(np.maximum(1,f)/centre)/width)**2)
 for layer,rpm in enumerate([1200,2400,4200,6600,3000,5400]):
  driven=layer in (1,2,3)
  ratio=mix*(.68 if driven else 1.12)
  raw=(1-ratio)*donors[primary,layer]+ratio*donors[secondary,layer]
  # Exterior chase perspective. Broad low-mid body, restrained intake,
  # no boosted presence peak and a gradual roll-off above the exhaust.
  eq=3.0*band(pipe,.65)+(2.1 if driven else .6)*band(intake,.63)
  eq+=tilt*.46*np.tanh(np.log2(np.maximum(1,f)/740))
  eq-=4.2*band(840,.62)+5.7*band(2400,.85)
  eq-=10*np.log10(1+(f/(2750 if driven else 1830))**4)
  eq-=10*np.log10(1+(42/np.maximum(1,f))**4)
  response=10**(eq/20)*(1+.105*np.exp(-2j*np.pi*f*delay/1000))
  spec=np.fft.rfft(raw)*response
  # Cap unusually narrow whistles in the microphone signal.
  cap=np.linalg.norm(spec)*np.interp(f,[0,220,500,950,3400],[.48,.42,.26,.13,.06])
  spec*=np.minimum(1,cap/np.maximum(np.abs(spec),1e-9))
  y=extend(spec,rpm,groups[primary][0],rng)
  gain=[.148,.172,.177,.164,.152,.155][layer]
  if layer>=4: gain*=10**(coast*.7/20)
  yield np.rint(32767*np.tanh(y*gain)).astype('<i2')

if __name__=='__main__':
 # For a fast re-mix pass a previously exported seven-family WAV as argv[2].
 if len(sys.argv)>2:
  sr,pcm=wavfile.read(sys.argv[2])
  assert sr==rate and pcm.size==len(groups)*6*length
  donors=pcm.reshape(len(groups),6,length).astype(float)/32768.
 else:
  donors=np.array([[loop(c,rpm,n) for c,rpm in zip(clips,[1200,2400,4200,6600,3000,5400])]
                   for n,clips in groups],dtype=float)/32768.
 banks=[layer for profile in profiles for layer in render_car(donors,profile)]
 wavfile.write(sys.argv[1],rate,np.concatenate(banks))
