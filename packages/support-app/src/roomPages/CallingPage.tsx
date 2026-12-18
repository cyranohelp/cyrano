import type UserProfile from "../room/UserProfile.ts";
import useTexts from "../texts/useTexts.ts";
import Icon from "../ui/Icon.tsx";
import Portrait from "../ui/Portrait.tsx";

interface Props {
  /** The user's name and photo. */
  userProfile: UserProfile;
  /** Whether the user's desktop app said that the helper call rings. */
  ringing: boolean;
  onHangUp: () => void;
}

/**
 * The helper call that the helper makes, until the user answers it: the user's
 * portrait in a ring that stays still until the helper call rings, then pulses,
 * and the line that says whether it rings yet.
 */
export default function CallingPage({ userProfile, ringing, onHangUp }: Props) {
  const { room } = useTexts();
  const { name, photoUrl } = userProfile;
  return (
    <div className="page page-centred">
      <div className="room-pulse">
        <span
          className={
            ringing
              ? "room-pulse-ring room-pulse-ring-ringing"
              : "room-pulse-ring room-pulse-ring-still"
          }
          aria-hidden="true"
        />
        <Portrait name={name} photoUrl={photoUrl} size={96} />
      </div>
      <div className="heading">
        <h1 className="title">{room.callingTitle(name)}</h1>
        <p className="lead">{room.callingText(name)}</p>
      </div>
      <div
        className={ringing ? "presence presence-ringing" : "presence"}
        role="status"
      >
        <span className="presence-dot-box" aria-hidden="true">
          {ringing ? (
            <Icon name="handset" size={20} strokeWidth={2.6} />
          ) : (
            <span className="spinner spinner-presence" />
          )}
        </span>
        <span>
          {ringing ? room.ringingComputer(name) : room.reachingComputer(name)}
        </span>
      </div>
      <button
        type="button"
        className="button button-secondary"
        onClick={onHangUp}
      >
        {room.hangUp}
      </button>
    </div>
  );
}
