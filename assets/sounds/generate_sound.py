#!/usr/bin/env python3
"""
Generate a satisfying piece movement sound effect for board games.
Creates a short, percussive "click" sound with some wood-like resonance.
No external dependencies required.
"""

import wave
import struct
import math
import random

# Audio parameters
SAMPLE_RATE = 44100
DURATION = 0.15  # 150ms
AMPLITUDE = 0.6

# Generate samples
num_samples = int(SAMPLE_RATE * DURATION)

# Create a percussive click with wood-like resonance
freq1 = 600   # Primary resonance (wood-like)
freq2 = 1200  # First harmonic
freq3 = 300   # Sub harmonic for depth

samples = []

for i in range(num_samples):
    t = i / SAMPLE_RATE
    
    # Create envelope: sharp attack, quick decay
    attack = 0.002  # 2ms
    decay = 0.08    # 80ms
    release = 0.07  # 70ms
    
    if t < attack:
        envelope = t / attack
    elif t < (attack + decay):
        envelope = 1.0 - 0.8 * ((t - attack) / decay)
    elif t < (attack + decay + release):
        envelope = 0.2 * (1.0 - ((t - attack - decay) / release))
    else:
        envelope = 0.0
    
    # Generate the sound with multiple harmonics
    signal = (
        0.5 * math.sin(2 * math.pi * freq1 * t) +
        0.25 * math.sin(2 * math.pi * freq2 * t) +
        0.15 * math.sin(2 * math.pi * freq3 * t) +
        # Add some noise for percussive character
        0.1 * random.uniform(-1, 1)
    )
    
    # Apply envelope
    signal = signal * envelope * AMPLITUDE
    
    # Convert to 16-bit PCM
    sample = int(signal * 32767)
    sample = max(-32768, min(32767, sample))  # Clamp
    samples.append(sample)

# Write WAV file
output_file = "piece_move.wav"
with wave.open(output_file, 'w') as wav_file:
    wav_file.setnchannels(1)  # Mono
    wav_file.setsampwidth(2)  # 16-bit
    wav_file.setframerate(SAMPLE_RATE)
    
    # Write samples
    for sample in samples:
        wav_file.writeframes(struct.pack('<h', sample))

print(f"Generated {output_file}")
print(f"Duration: {DURATION}s")
print(f"Sample rate: {SAMPLE_RATE}Hz")
print(f"Total samples: {len(samples)}")

