import type { Nodes, Root } from "mdast";

const HTML_COMMENT = /<!--.*?-->/gsu;

function removeHtmlCommentsFrom(node: Nodes): void {
  if (!("children" in node)) {
    return;
  }
  // Backwards, so that removing a child leaves the indices still to visit.
  for (const [index, child] of [...node.children.entries()].reverse()) {
    if (child.type === "html") {
      child.value = child.value.replace(HTML_COMMENT, "");
      if (child.value.trim() === "") {
        node.children.splice(index, 1);
      }
    } else {
      removeHtmlCommentsFrom(child);
    }
  }
}

/**
 * The remark plugin that drops the HTML comments of the site's Markdown, which
 * would otherwise reach the published pages: they are notes for the developer,
 * such as the privacy policy's `TO CONFIRM`.
 */
export default function removeHtmlComments(): (root: Root) => void {
  return removeHtmlCommentsFrom;
}
