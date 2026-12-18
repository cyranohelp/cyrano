import type UserProfile from "./room/UserProfile.ts";
import useTexts from "./texts/useTexts.ts";
import Portrait from "./ui/Portrait.tsx";

interface Props {
  /** The user whose room the app is in, or null while locked. */
  userProfile: UserProfile | null;
  offline: boolean;
}

/** Cyrano's mark and name, and whom the helper helps. */
export default function Header({ userProfile, offline }: Props) {
  const texts = useTexts();
  return (
    <>
      <header className="header">
        <img src="/favicon.svg" alt="" width={36} height={36} />
        <div className="header-title">Cyrano</div>
        {userProfile !== null && (
          <div className="header-user">
            <Portrait
              name={userProfile.name}
              photoUrl={userProfile.photoUrl}
              size={32}
            />
            <span>{texts.room.helping(userProfile.name)}</span>
          </div>
        )}
      </header>
      {offline && (
        <div className="offline-banner" role="status">
          {texts.common.offline}
        </div>
      )}
    </>
  );
}
