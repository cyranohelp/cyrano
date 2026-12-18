"""Synthesizes the desktop app's sound effects, as 48 kHz mono 16-bit WAV files.

Run as `python3 assets/sounds/make_sound_effects.py assets/sounds` from the
repository's root. It needs nothing but Python's standard library, and writes
the same files at every run. The desktop app's `cpal-sound-effect-player`
embeds them, and reads them as this script writes them: the canonical 44-byte
header, then the samples.

- `knocks.wav`: three quick wooden knocks, after "les trois coups" that open a
  play in a French theatre.
- `bell-rising.wav`: a small bell's two rising notes, after the bell that
  calls a theatre's audience in.
- `bell-falling.wav`: the same two notes, falling.
- `ringtone.wav`: a marimba's rising phrase, played twice, which the desktop
  app repeats while a helper call rings. The site's remote support demo plays
  it too: after changing it, run `pnpm --filter @cyrano/site demo-sounds`,
  which encodes it for the site.
"""

import math
import random
import struct
import sys
import wave

SAMPLE_RATE = 48_000
PEAK = 0.7
# The lower and the higher note of the bell: E6 and B6, a fifth apart.
BELL_LOW_HZ = 1318.5
BELL_HIGH_HZ = 1975.5


def knock(body_hz: float, loudness: float, seed: int) -> list[float]:
    """One knock on wood: a short click of filtered noise, then the wood's
    damped resonances."""
    noise = random.Random(seed)
    # (frequency ratio to the body, amplitude, decay per second)
    modes = [(1.0, 1.0, 26.0), (2.31, 0.45, 48.0), (3.9, 0.22, 80.0), (6.2, 0.1, 130.0)]
    samples = []
    low_passed_noise = 0.0
    for index in range(int(0.32 * SAMPLE_RATE)):
        time = index / SAMPLE_RATE
        attack = min(1.0, time / 0.004)
        resonance = sum(
            amplitude * math.exp(-decay * time) * math.sin(2 * math.pi * body_hz * ratio * time)
            for ratio, amplitude, decay in modes
        )
        low_passed_noise += 0.18 * (noise.uniform(-1, 1) - low_passed_noise)
        click = low_passed_noise * math.exp(-170.0 * time) * 1.6
        samples.append(loudness * attack * (resonance + click))
    return samples


def bell(hz: float, loudness: float, duration: float) -> list[float]:
    """One note of a small hand bell: inharmonic partials, the high ones
    dying first."""
    partials = [(1.0, 1.0, 5.0), (2.0, 0.5, 7.0), (2.76, 0.35, 9.0), (5.4, 0.2, 14.0), (8.9, 0.08, 22.0)]
    samples = []
    for index in range(int(duration * SAMPLE_RATE)):
        time = index / SAMPLE_RATE
        attack = min(1.0, time / 0.002)
        samples.append(
            loudness
            * attack
            * sum(
                amplitude * math.exp(-decay * time) * math.sin(2 * math.pi * hz * ratio * time)
                for ratio, amplitude, decay in partials
            )
        )
    return samples


def mallet(hz: float, loudness: float, duration: float) -> list[float]:
    """One note of a marimba: the bar's fundamental, and its fourth and
    tenth partials, which ring briefly, with a soft knock at the start."""
    partials = [(1.0, 1.0, 7.0), (3.93, 0.25, 32.0), (9.2, 0.06, 70.0)]
    samples = []
    for index in range(int(duration * SAMPLE_RATE)):
        time = index / SAMPLE_RATE
        attack = min(1.0, time / 0.003)
        samples.append(
            loudness
            * attack
            * sum(
                amplitude * math.exp(-decay * time) * math.sin(2 * math.pi * hz * ratio * time)
                for ratio, amplitude, decay in partials
            )
        )
    return samples


def mix(parts: list[tuple[float, list[float]]], length_seconds: float) -> list[float]:
    """The parts, each from its start in seconds, normalized, with the last
    30 ms faded out so that the cut is not heard."""
    total = [0.0] * int(length_seconds * SAMPLE_RATE)
    for start_seconds, samples in parts:
        start = int(start_seconds * SAMPLE_RATE)
        for offset, sample in enumerate(samples):
            if start + offset < len(total):
                total[start + offset] += sample
    peak = max(abs(sample) for sample in total)
    fade_length = int(0.03 * SAMPLE_RATE)
    for offset in range(fade_length):
        total[len(total) - 1 - offset] *= offset / fade_length
    return [PEAK * sample / peak for sample in total]


def write(path: str, samples: list[float]) -> None:
    with wave.open(path, "wb") as file:
        file.setnchannels(1)
        file.setsampwidth(2)
        file.setframerate(SAMPLE_RATE)
        file.writeframes(b"".join(struct.pack("<h", round(sample * 32767)) for sample in samples))


def knocks() -> list[float]:
    gap = 0.075
    # The last knock a little lower and fuller: it closes the phrase.
    parts = [
        (0.02 + number * gap, knock(body_hz, loudness, number + 1))
        for number, (body_hz, loudness) in enumerate([(230.0, 0.75), (227.0, 0.85), (216.0, 1.0)])
    ]
    # Short: the desktop app listens only once they have played.
    return mix(parts, 0.02 + 2 * gap + 0.25)


def bell_notes(first_hz: float, second_hz: float) -> list[float]:
    return mix([(0.02, bell(first_hz, 0.8, 0.9)), (0.19, bell(second_hz, 1.0, 1.0))], 1.2)


def ringtone() -> list[float]:
    # G5, C6, E6 and C6 again, twice.
    phrase = [(784.0, 0.8), (1046.5, 0.9), (1318.5, 1.0), (1046.5, 0.85)]
    note_gap = 0.14
    phrase_gap = 0.85
    parts = [
        (0.02 + repeat * phrase_gap + number * note_gap, mallet(hz, loudness, 0.6))
        for repeat in range(2)
        for number, (hz, loudness) in enumerate(phrase)
    ]
    return mix(parts, 0.02 + phrase_gap + 3 * note_gap + 0.6)


if __name__ == "__main__":
    directory = sys.argv[1]
    write(f"{directory}/knocks.wav", knocks())
    write(f"{directory}/bell-rising.wav", bell_notes(BELL_LOW_HZ, BELL_HIGH_HZ))
    write(f"{directory}/bell-falling.wav", bell_notes(BELL_HIGH_HZ, BELL_LOW_HZ))
    write(f"{directory}/ringtone.wav", ringtone())
