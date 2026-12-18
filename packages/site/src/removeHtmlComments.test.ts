import { unified } from "@astrojs/markdown-remark";
import { expect, it } from "vitest";
import removeHtmlComments from "./removeHtmlComments.ts";

it("drops a comment that stands between paragraphs", async () => {
  // Setup SUT
  const markdownRenderer = await unified({
    remarkPlugins: [removeHtmlComments],
  }).createRenderer({});

  // Exercise
  const markdownRenderResult = await markdownRenderer.render(
    "Before.\n\n<!-- TO CONFIRM: the contact address. -->\n\nAfter.\n",
  );

  // Verify
  expect(markdownRenderResult.code).toBe("<p>Before.</p>\n<p>After.</p>");
});

it("drops a comment indented under a list item", async () => {
  // Setup SUT
  const markdownRenderer = await unified({
    remarkPlugins: [removeHtmlComments],
  }).createRenderer({});

  // Exercise
  const markdownRenderResult = await markdownRenderer.render(
    "- **How long:** while you have an account.\n  <!-- TO CONFIRM: how long. -->\n",
  );

  // Verify
  expect(markdownRenderResult.code).toBe(
    "<ul>\n<li><strong>How long:</strong> while you have an account.</li>\n</ul>",
  );
});

it("keeps the HTML beside a comment", async () => {
  // Setup SUT
  const markdownRenderer = await unified({
    remarkPlugins: [removeHtmlComments],
  }).createRenderer({});

  // Exercise
  const markdownRenderResult = await markdownRenderer.render(
    'Write to <abbr title="the developer">us</abbr><!-- a note -->.\n',
  );

  // Verify
  expect(markdownRenderResult.code).toBe(
    '<p>Write to <abbr title="the developer">us</abbr>.</p>',
  );
});
