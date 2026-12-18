import { useEffect, useState } from "react";

interface Props {
  stream: MediaStream;
  /** Said by assistive technologies while the voice is heard. */
  speakingLabel: string;
}

/** Each bar's share of the level, as the canvas staggers their heights. */
const BAR_WEIGHTS = [0.45, 0.9, 0.65, 1];
/** A level below this is silence. */
const SPEAKING_LEVEL = 0.04;

/** Four bars that rise with the user's voice. */
export default function VoiceMeter({ stream, speakingLabel }: Props) {
  const [level, setLevel] = useState(0);
  const audioTrackCount = stream.getAudioTracks().length;

  useEffect(() => {
    if (audioTrackCount === 0) {
      return;
    }
    const audioContext = new AudioContext();
    const analyser = audioContext.createAnalyser();
    analyser.fftSize = 512;
    audioContext.createMediaStreamSource(stream).connect(analyser);
    const samples = new Float32Array(analyser.fftSize);
    let frame = 0;
    const measure = () => {
      analyser.getFloatTimeDomainData(samples);
      let sum = 0;
      for (const sample of samples) {
        sum += sample * sample;
      }
      setLevel(Math.min(1, Math.sqrt(sum / samples.length) * 6));
      frame = requestAnimationFrame(measure);
    };
    measure();
    return () => {
      cancelAnimationFrame(frame);
      void audioContext.close();
    };
  }, [stream, audioTrackCount]);

  const speaking = level > SPEAKING_LEVEL;
  return (
    <div
      className="voice-meter"
      {...(speaking
        ? { role: "img", "aria-label": speakingLabel }
        : { "aria-hidden": true })}
    >
      {BAR_WEIGHTS.map((weight) => (
        <span
          key={weight}
          style={{
            transform: `scaleY(${0.2 + 0.8 * Math.min(1, level * weight * 2)})`,
          }}
        />
      ))}
    </div>
  );
}
