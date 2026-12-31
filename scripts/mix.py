"""Regenerate the embedded, mono 22050 Hz signed PCM loop. Never opens a device."""
from array import array
from io import BytesIO
from math import exp, pi, sin, tanh
from pathlib import Path
from random import Random
import subprocess
import sys
import wave

RATE = 22050
TAU = 2 * pi
rng = Random(107)
track = [0.] * (RATE * 36)

layers = {name: [0.] * (45 * RATE) for name in ("voice", "bell", "bark", "buzz")}
offset_samples = 0

def add(start, samples, layer):
    pos = round(start * RATE)
    for i, sample in enumerate(samples):
        idx = (pos+i) % len(track)
        track[idx] += sample
        layers[layer][offset_samples + idx] += sample

def speak(voice, text):
    wav = subprocess.check_output(["espeak-ng", "--stdout", "-v", voice,
                                   "-s", "158", text])
    with wave.open(BytesIO(wav)) as f:
        assert (f.getframerate(), f.getnchannels(), f.getsampwidth()) == (RATE,1,2)
        samples = array("h", f.readframes(RATE * 4))
    if sys.byteorder == "big":
        samples.byteswap()
    peak = max(map(abs, samples))
    return (1.2*x/peak for x in samples)

def sound(kind, hz):
    phase = 0
    for i in range(RATE):
        t = i/RATE
        if kind == "bell":
            y = sum(sin(TAU*hz*t*k)*exp(-t*k*6)/k for k in (1,2.38,4.14))
        elif kind == "bark":
            phase += TAU*hz*(1+0.7*sin(17*t))/RATE
            y = (tanh(3*sin(phase)) + 0.6*sin(phase*4) +
                 rng.uniform(-0.45,0.45))*exp(-((t-.095)/.068)**2)
        else:
            phase += TAU*hz*(1+.18*sin(38*t))/RATE
            y = .6*tanh(4*sin(phase))*exp(-5*t)
        yield y*min(1, i/150, (RATE-i)/300)

for n, (voice, words) in enumerate([
    ("en-us+m3","Wake up!"), ("cmn+f3","起床了！"), ("ru+m2","Подъём!"),
    ("en+f4","Get up!"), ("ru+f2","Пора вставать!"), ("cmn+m3","快醒醒！"),
    ("en-us+m1","Open your eyes!"), ("cmn+f4","别睡了！"), ("ru+m3","Просыпайся!"),
    ("en+f2","Feet on the floor!"), ("ru+f3","Вставай!"), ("cmn+m2","快起来！")
]):
    t = n*3
    add(t+.14, speak(voice, words), "voice")
    add(t, sound("bell", rng.randint(820,1200)), "bell")
    for offset in (.92,1.26) if n%2 else (1.14,):
        add(t+offset, sound("bark", rng.randint(105,185)), "bark")
    for i in range(2+n%3):
        add(t+1.85+i*.26, sound("buzz", rng.randint(495,830)), "buzz")

def save(name, samples):
    data = array("h", (round(28200*tanh(x)) for x in samples))
    if sys.byteorder == "big":
        data.byteswap()
    (Path(__file__).resolve().parents[1]/"assets"/name).write_bytes(data.tobytes())

if "--stems-only" not in sys.argv:
    save("alarm.pcm", track)
offset_samples = RATE * 36
track = [0.] * (RATE * 9)
for i,(voice,words) in enumerate([("en-us+f3","It's ten A M!"),
                                  ("cmn+m2","上午十点了！"),("ru+m3","Десять утра!")]):
    add(3*i+.1, speak(voice,words), "voice")
    add(3*i+1.7,sound("bell",960), "bell")
    add(3*i+2,sound("bark",165), "bark")
if "--stems-only" not in sys.argv:
    save("ten.pcm",track)

for name, layer in layers.items():
    save(name + ".pcm", layer)
