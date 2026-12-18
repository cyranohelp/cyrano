import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import { expect, it } from "vitest";

interface SiteRequest {
  uri: string;
  headers: Record<string, { value: string }>;
  querystring: Record<string, { value: string }>;
}

interface Redirect {
  statusCode: number;
  headers: { location: { value: string } };
}

/** The function CloudFront runs, as it runs it: by its name, from its code. */
function loadHandler(): (event: {
  request: SiteRequest;
}) => SiteRequest | Redirect {
  const code = readFileSync(
    new URL("../functions/siteRequest.js", import.meta.url),
    "utf8",
  );
  return runInNewContext(`${code}\nhandler`) as (event: {
    request: SiteRequest;
  }) => SiteRequest | Redirect;
}

it.each([
  ["/", "/index.html"],
  ["/it/", "/it/index.html"],
  ["/it", "/it/index.html"],
  ["/lt/privacy/", "/lt/privacy/index.html"],
  ["/lt/privacy", "/lt/privacy/index.html"],
  ["/styles/site.css", "/styles/site.css"],
  ["/downloads/Cyrano.dmg", "/Cyrano.dmg"],
  ["/downloads/cyrano_amd64.deb", "/cyrano_amd64.deb"],
])("serves %s from %s", (uri, servedUri) => {
  // Setup SUT
  const handler = loadHandler();

  // Exercise
  const result = handler({
    request: {
      uri,
      headers: { host: { value: "cyrano.help" } },
      querystring: {},
    },
  });

  // Verify
  expect(result).toMatchObject({ uri: servedUri });
});

it("redirects www to the apex, keeping the path and the query string", () => {
  // Setup SUT
  const handler = loadHandler();

  // Exercise
  const result = handler({
    request: {
      uri: "/it/",
      headers: { host: { value: "www.cyrano.help" } },
      querystring: { ref: { value: "mail" } },
    },
  });

  // Verify
  expect(result).toEqual({
    statusCode: 301,
    statusDescription: "Moved Permanently",
    headers: {
      location: { value: "https://cyrano.help/it/?ref=mail" },
    },
  });
});
