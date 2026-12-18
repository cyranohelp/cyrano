/** A width and a height, in CSS pixels. */
interface Size {
  width: number;
  height: number;
}

/**
 * Where the computer's toolbar goes in a remote support session: its
 * orientation, the room kept for it beside or under the user's screen, and its
 * centre, from the page's top left corner.
 */
interface ToolbarPlacement {
  orientation: "vertical" | "horizontal";
  reservedRight: number;
  reservedBottom: number;
  centre: { x: number; y: number };
}

/**
 * The toolbar's thickness: an M icon button, 52, with the toolbar's padding of
 * 8 and border of 1 on each side, as supportApp.css draws them.
 */
const TOOLBAR_THICKNESS = 70;
/**
 * The vertical toolbar's length, a little more than its grip, portrait, voice
 * meter, time and three tools take in supportApp.css.
 */
const VERTICAL_TOOLBAR_LENGTH = 340;
/** The space between the toolbar and the screen, or the page's edge. */
const MARGIN = 12;
/** The room that the toolbar takes beside or under the screen. */
const RESERVED = TOOLBAR_THICKNESS + 2 * MARGIN;
/** How far above the page's bottom edge a toolbar over the screen sits. */
const OVER_SCREEN_BOTTOM = 20;

/**
 * The toolbar's place in a page of `pageSize`, around a video of `videoSize`
 * fitted in it whole: vertical, on the right of the screen, when there is room
 * beside it; horizontal, under the screen, when there is room below it; and
 * horizontal over the screen's bottom when there is no room. The screen keeps
 * its size: it moves over to make room.
 */
export default function toolbarPlacement(
  pageSize: Size,
  videoSize: Size,
): ToolbarPlacement {
  const scale = Math.min(
    pageSize.width / videoSize.width,
    pageSize.height / videoSize.height,
  );
  const screenWidth = videoSize.width * scale;
  const screenHeight = videoSize.height * scale;
  if (
    pageSize.width - screenWidth >= RESERVED &&
    pageSize.height >= VERTICAL_TOOLBAR_LENGTH + 2 * MARGIN
  ) {
    // The screen centres in what the toolbar leaves of the page.
    const screenRight = (pageSize.width - RESERVED + screenWidth) / 2;
    return {
      orientation: "vertical",
      reservedRight: RESERVED,
      reservedBottom: 0,
      centre: {
        x: screenRight + MARGIN + TOOLBAR_THICKNESS / 2,
        y: pageSize.height / 2,
      },
    };
  }
  if (pageSize.height - screenHeight >= RESERVED) {
    const screenBottom = (pageSize.height - RESERVED + screenHeight) / 2;
    return {
      orientation: "horizontal",
      reservedRight: 0,
      reservedBottom: RESERVED,
      centre: {
        x: pageSize.width / 2,
        y: screenBottom + MARGIN + TOOLBAR_THICKNESS / 2,
      },
    };
  }
  return {
    orientation: "horizontal",
    reservedRight: 0,
    reservedBottom: 0,
    centre: {
      x: pageSize.width / 2,
      y: pageSize.height - OVER_SCREEN_BOTTOM - TOOLBAR_THICKNESS / 2,
    },
  };
}
