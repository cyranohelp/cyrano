import { type ReactNode, useState } from "react";
import type { SupportKey } from "../generated/support-wasm/cyrano_support_wasm.js";
import CodePage from "../keyPages/CodePage.tsx";
import SavedNamesPage from "../keyPages/SavedNamesPage.tsx";
import SaveKeyPage from "../keyPages/SaveKeyPage.tsx";
import StartPage from "../keyPages/StartPage.tsx";
import UnlockPage from "../keyPages/UnlockPage.tsx";
import type ReceivedSupportKey from "../pairing/ReceivedSupportKey.ts";
import type SavedName from "./SavedName.ts";

/**
 * The page that the support app shows while it is locked: the start, the saved
 * names if there are any, else the two ways in; the two ways in, to add
 * someone; the pairing code; saving the support key that the code gave; or
 * unlocking with a saved one, under one of the saved names or none.
 */
type Route =
  | { page: "start" }
  | { page: "add" }
  | { page: "code" }
  | { page: "saveKey"; receivedSupportKey: ReceivedSupportKey }
  | { page: "unlock"; name: string | null };

interface Props {
  /**
   * The names under which the helper saved keys on this device, with their
   * users' photos.
   */
  savedNames: SavedName[];
  receiveSupportKey: (pairingCode: string) => Promise<ReceivedSupportKey>;
  /** The helper saved the support key that pairing gave. */
  onKeySaved: (receivedSupportKey: ReceivedSupportKey) => void;
  onUnlocked: (name: string, supportKey: SupportKey) => void;
  /** The helper removed a saved name from the list. */
  onRemove: (name: string) => void;
}

/**
 * The pages before the support app is unlocked: receiving a support key by its
 * code and saving it, or unlocking with a saved one. They unmount once it is
 * unlocked, so locking it again starts over.
 */
export default function KeyPages({
  savedNames,
  receiveSupportKey,
  onKeySaved,
  onUnlocked,
  onRemove,
}: Props) {
  const [{ current, leaving, direction }, setNavigation] = useState<Navigation>(
    {
      current: { route: { page: "start" }, step: 0 },
      leaving: null,
      direction: null,
    },
  );
  const go = (to: Route, wayGone: "forward" | "back") =>
    setNavigation({
      current: { route: to, step: current.step + 1 },
      leaving: current,
      direction: wayGone,
    });
  const goForward = (to: Route) => go(to, "forward");
  const goBack = (to: Route) => go(to, "back");
  const toStart = () => goBack({ page: "start" });
  // Back from a way in goes to the two ways in, where the helper chose it,
  // which is the start when no name is saved.
  const toWaysIn = () =>
    goBack(savedNames.length === 0 ? { page: "start" } : { page: "add" });
  const startPage = (onBack: (() => void) | null) => (
    <StartPage
      onHaveCode={() => goForward({ page: "code" })}
      onHaveKey={() => goForward({ page: "unlock", name: null })}
      onBack={onBack}
    />
  );
  // One list, keyed by step, so that the page that leaves keeps its state
  // while it slides away, and the one that enters plays its push.
  const shownSteps = leaving === null ? [current] : [leaving, current];
  return (
    <div className="key-pages">
      {shownSteps.map((shownStep) =>
        shownStep === leaving ? (
          <div
            key={shownStep.step}
            className={`page-leaving page-leaving-${direction}`}
            // Only the entering page is there for the helper.
            inert
            aria-hidden
            onAnimationEnd={(event) => {
              // Its own push, not an animation within the page.
              if (event.target === event.currentTarget) {
                setNavigation((navigation) => ({
                  ...navigation,
                  leaving: null,
                }));
              }
            }}
          >
            {pageOf(shownStep.route)}
          </div>
        ) : (
          <div
            key={shownStep.step}
            className={
              direction === null ? undefined : `page-entering-${direction}`
            }
          >
            {pageOf(shownStep.route)}
          </div>
        ),
      )}
    </div>
  );

  function pageOf(route: Route): ReactNode {
    switch (route.page) {
      case "start":
        return savedNames.length === 0 ? (
          startPage(null)
        ) : (
          <SavedNamesPage
            savedNames={savedNames}
            onChoose={(name) => goForward({ page: "unlock", name })}
            onAdd={() => goForward({ page: "add" })}
          />
        );
      case "add":
        return startPage(toStart);
      case "code":
        return (
          <CodePage
            receiveSupportKey={receiveSupportKey}
            onReceived={(receivedSupportKey) =>
              goForward({ page: "saveKey", receivedSupportKey })
            }
            onBack={toWaysIn}
          />
        );
      case "saveKey":
        return (
          <SaveKeyPage
            receivedSupportKey={route.receivedSupportKey}
            onSaved={() => onKeySaved(route.receivedSupportKey)}
          />
        );
      case "unlock":
        return (
          <UnlockPage
            // A new name starts a new form, for the password manager to fill.
            key={route.name}
            initialName={route.name}
            onUnlocked={onUnlocked}
            onBack={route.name === null ? toWaysIn : toStart}
            onRemove={(name) => {
              onRemove(name);
              toStart();
            }}
          />
        );
    }
  }
}

/**
 * Where the helper is, the page they just left while it slides away, and which
 * way they went, for the push: none at the start.
 */
interface Navigation {
  current: ShownStep;
  leaving: ShownStep | null;
  direction: "forward" | "back" | null;
}

/** A page of the helper's way, numbered by the steps they took to reach it. */
interface ShownStep {
  route: Route;
  step: number;
}
