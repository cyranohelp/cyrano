import { execFileSync } from "node:child_process";

/**
 * The commit the site is built from, read once at build time. Every page names
 * it in `<meta name="cyrano-commit">`, which tells the deployment that serves
 * it.
 */
export default execFileSync("git", ["rev-parse", "HEAD"], {
  encoding: "utf8",
}).trim();
