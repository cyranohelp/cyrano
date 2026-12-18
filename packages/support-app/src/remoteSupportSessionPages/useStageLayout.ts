import { useEffect, useState } from "react";
import useElementSize from "./useElementSize.ts";

interface Size {
  width: number;
  height: number;
}

/** A screen's shape until its video says its own. */
const USUAL_SCREEN = { width: 16, height: 10 };

/**
 * The stage's size, the video's own, and the video's at the largest that fits
 * in the stage whole, kept as either changes: a window resizes, a phone turns,
 * or the user's screen changes resolution.
 */
export default function useStageLayout(
  stageElement: HTMLElement | null,
  videoElement: HTMLVideoElement | null,
): { stage: Size; video: Size; fittedVideo: Size } {
  const stage = useElementSize(stageElement);
  const [video, setVideo] = useState<Size>(USUAL_SCREEN);

  useEffect(() => {
    if (videoElement === null) {
      return;
    }
    const readSize = () => {
      // A video without a frame yet has no size.
      if (videoElement.videoWidth > 0) {
        setVideo({
          width: videoElement.videoWidth,
          height: videoElement.videoHeight,
        });
      }
    };
    videoElement.addEventListener("resize", readSize);
    videoElement.addEventListener("loadedmetadata", readSize);
    readSize();
    return () => {
      videoElement.removeEventListener("resize", readSize);
      videoElement.removeEventListener("loadedmetadata", readSize);
    };
  }, [videoElement]);

  const scale = Math.min(
    stage.width / video.width,
    stage.height / video.height,
  );
  return {
    stage,
    video,
    fittedVideo: { width: video.width * scale, height: video.height * scale },
  };
}
