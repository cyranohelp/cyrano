import type { App } from "aws-cdk-lib";
import { existsSync } from "node:fs";
import path from "node:path";

const infraDirectory = path.resolve(import.meta.dirname, "..");

interface RequiredPath {
  /** The name of the context value that replaces `defaultPath`. */
  name: string;
  defaultPath: string;
  /** The file that the path holds once the build is there. */
  requiredFile: string;
  /** The sentence that says how to build it, without its full stop. */
  howToBuild: string;
  /** The placeholder to deploy in its place, relative to `infra`. */
  placeholderPath: string;
}

/**
 * Resolves a path of the context, relative to the `infra` directory, and throws
 * unless it holds its required file.
 */
function readRequiredPath(
  app: App,
  {
    name,
    defaultPath,
    requiredFile,
    howToBuild,
    placeholderPath,
  }: RequiredPath,
): string {
  const contextPath: unknown = app.node.tryGetContext(name);
  const requiredPath = path.resolve(
    infraDirectory,
    typeof contextPath === "string" ? contextPath : defaultPath,
  );
  if (!existsSync(path.join(requiredPath, requiredFile))) {
    throw new Error(
      `No ${requiredFile} in ${requiredPath}. ${howToBuild}, or deploy the placeholder with \`-c ${name}=${placeholderPath}\`.`,
    );
  }
  return requiredPath;
}

/**
 * Reads where the builds of the site, the relay server and the support app are.
 * The context values `sitePath`, `relayServerCodePath` and `supportAppPath`
 * (`cdk deploy -c name=path`), relative to the `infra` directory, replace the
 * defaults: the site package's build, `cargo lambda`'s output and the support
 * package's build.
 */
export default function readSourcePaths(app: App): {
  sitePath: string;
  relayServerCodePath: string;
  supportAppPath: string;
} {
  return {
    sitePath: readRequiredPath(app, {
      name: "sitePath",
      defaultPath: "../site/dist",
      requiredFile: "index.html",
      howToBuild: "Build the site with `mise run site:build`",
      placeholderPath: "placeholders/site",
    }),
    relayServerCodePath: readRequiredPath(app, {
      name: "relayServerCodePath",
      defaultPath: "../../target/lambda/cyrano-lambda-relay-server",
      requiredFile: "bootstrap",
      howToBuild:
        "Build the relay server with `cargo lambda build --release --arm64 -p cyrano-lambda-relay-server`",
      placeholderPath: "placeholders/relay-server",
    }),
    supportAppPath: readRequiredPath(app, {
      name: "supportAppPath",
      defaultPath: "../support-app/dist",
      requiredFile: "index.html",
      howToBuild: "Build the support app with `mise run support-app:build`",
      placeholderPath: "placeholders/support-app",
    }),
  };
}
