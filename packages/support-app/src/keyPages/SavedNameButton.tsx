import { useEffect, useState } from "react";
import type SavedName from "../app/SavedName.ts";
import photoBlob from "../room/photoBlob.ts";
import Icon from "../ui/Icon.tsx";
import Portrait from "../ui/Portrait.tsx";

interface Props {
  savedName: SavedName;
  onChoose: () => void;
}

/**
 * A saved name to choose, with the portrait of its user: a row of the start
 * page's choices.
 */
export default function SavedNameButton({ savedName, onChoose }: Props) {
  const { name, userPhoto } = savedName;
  const [photoUrl, setPhotoUrl] = useState<string | null>(null);

  // The photo's object URL lasts as long as the button shows it.
  useEffect(() => {
    if (userPhoto === null) {
      return;
    }
    const newPhotoUrl = URL.createObjectURL(photoBlob(userPhoto));
    setPhotoUrl(newPhotoUrl);
    return () => {
      URL.revokeObjectURL(newPhotoUrl);
      setPhotoUrl(null);
    };
  }, [userPhoto]);

  return (
    <button type="button" className="choice" onClick={onChoose}>
      <Portrait name={name} photoUrl={photoUrl} size={60} />
      <span className="choice-label">{name}</span>
      <Icon name="chevron" size={24} strokeWidth={2.4} />
    </button>
  );
}
