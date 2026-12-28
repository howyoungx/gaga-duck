#!/usr/bin/env python3
"""What does a sound sound like to somebody who does not know what it is meant to be?

    ./target/quick/studio sounds /tmp/sounds                # every sound as a file
    python3 tools/hear.py yamnet.tflite /tmp/sounds/Snore-*.wav
    python3 tools/hear.py yamnet.tflite --all Fart /tmp/scenes/*.wav      # when in a scene is it heard, second by second

The ear is YAMNet: it has listened to two million recordings and names 521 everyday sounds. It runs on this computer and
sends nothing anywhere. It is not part of the repository (Apache licence, 4 MB):
https://storage.googleapis.com/mediapipe-models/audio_classifier/yamnet/float32/1/yamnet.tflite
Needs: pip install ai-edge-litert numpy scipy soundfile. What it said about GAGA is in docs/sound.md.
"""
import sys
import zipfile

import numpy as np
import soundfile
from ai_edge_litert.interpreter import Interpreter
from scipy.signal import resample_poly

RATE, LONG = 16000, 15600  # It listens to 0.975 s at a time.
model, files, word = sys.argv[1], sys.argv[2:], None
if files[0] == '--all':
    word, files = files[1], files[2:]
with zipfile.ZipFile(model) as z:
    NAMES = z.read(next(n for n in z.namelist() if n.endswith('.txt'))).decode().strip().splitlines()
ear = Interpreter(model_path=model, num_threads=2)
put, get = ear.get_input_details()[0]['index'], ear.get_output_details()[0]['index']
ear.resize_tensor_input(put, [1, LONG])
ear.allocate_tensors()

for f in files:
    x, rate = soundfile.read(f, dtype='float32', always_2d=True)
    x = resample_poly(x.mean(1), RATE // 100, rate // 100).astype(np.float32)
    if len(x) < LONG:  # A short one: in the middle of a second of silence.
        gap = LONG - len(x)
        x = np.pad(x, (gap // 2, gap - gap // 2))
    heard = []
    for at in range(0, len(x) - LONG + 1, LONG // 4):
        ear.set_tensor(put, x[None, at:at + LONG])
        ear.invoke()
        heard.append((at / RATE, ear.get_tensor(get).reshape(-1).copy()))
    best = np.max([h for _, h in heard], 0)
    print(f"{f.split('/')[-1]:20s}", ', '.join(f'{NAMES[k]} {best[k]:.2f}' for k in np.argsort(-best)[:6]))
    if word:
        k = NAMES.index(word)
        print(' ' * 20, ', '.join(f'{t:.1f} s {h[k]:.2f}' for t, h in heard if h[k] >= 0.2) or f'{word}: never')
