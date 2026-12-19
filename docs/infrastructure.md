# Infrastructure

Cyrano's site, and the relay server and the support app of remote support, run
on AWS, in one account, deployed with CDK from
[`packages/infra/`](../packages/infra) as one stage, `production`. Its
configuration is under `deployment` in [`cdk.json`](../packages/infra/cdk.json),
but for what identifies the account and its owner, and the budget, which the
deployment passes as context values from repository secrets (see
[GitHub](#github)), all described in
[`DeploymentConfiguration.ts`](../packages/infra/src/DeploymentConfiguration.ts).

Cyrano's service, as the AI provider, is not deployed until it opens. Its server
and back office, with their infrastructure and how to set them up, are not in
this repository. The relay server and the support app are free for everyone, and
deployed.

## System requirements

- [mise](https://mise.jdx.dev/), which installs the Node.js and pnpm versions
  pinned in [`mise.toml`](../mise.toml). Run `mise install`, then
  `pnpm install`.
- The AWS CLI, with a profile for the account (here `cyrano`).
- To build the relay server: `pip install cargo-lambda` (it brings Zig, which
  cross-compiles for arm64) and `rustup target add aarch64-unknown-linux-gnu`.
- To build the support app: Rust, for its WebAssembly bindings of the support
  protocol, and the wasm-bindgen that `mise install` installs.

`mise run qa` type-checks the infrastructure and runs its tests.

## Stacks

- `CyranoContinuousDelivery` (the stage's region): the GitHub OIDC identity
  provider, which an account can have only once.
- `CyranoEdge-production` (us-east-1): the certificates of the site and of the
  support app, which CloudFront only takes from us-east-1; GuardDuty for the
  region; the account's monthly cost budget.
- `Cyrano-production` (the stage's region): the site and its distribution, the
  Windows waiting list, analytics, the relay server, the support app, the
  workflows' roles, GuardDuty, and a CAA record that lets only Amazon issue
  certificates for the domain.
- `CyranoSiteRequests-production` (us-east-1): the delivery of the site's
  requests to analytics, which CloudWatch Logs configures only in us-east-1.
  After `Cyrano-production`, whose distribution it logs.

GuardDuty, in both regions, emails its findings of medium severity and above to
the address of the repository secret `ALERT_EMAIL`, and the budget emails it
when exceeded. Each of the two GuardDuty topics sends a subscription email
first: nothing arrives until it is confirmed.

The downloads bucket and the analytics bucket are kept when their stack is
deleted; the relay server's table, whose items all expire within hours, is not,
nor is the Windows waiting list's, which keeps sign-ups for a day.

## Deploying

A push to `main` runs [`push-main.yml`](../.github/workflows/push-main.yml), and
a push of a release tag [`push-tag.yml`](../.github/workflows/push-tag.yml):
both check the commit, then call
[`_deploy.yml`](../.github/workflows/_deploy.yml), which builds the site, the
relay server and the support app in one job, then deploys every stack with the
deployer role in another, which builds nothing: no build runs where the deployer
role can be taken. A commit of `main` with a release tag is left to the tag's
workflow. Deployments run one at a time, and one is skipped when production
already runs a later commit: a release and a push of `main` can finish their
checks in either order. The deployment runs in the GitHub environment
`production`, which only `main` and the tags `v*` may deploy to and which the
deployer role trusts, and which lists every deployment with its commit. A
deployment deploys the whole app from one commit, which every page of the site
names in `<meta name="cyrano-commit">`: [`releasing.md`](releasing.md) says
where each part shows it.

From a machine, with the account's credentials:

```sh
cargo lambda build --release --arm64 -p cyrano-lambda-relay-server
mise run site:build
mise run support-app:build
AWS_PROFILE=cyrano pnpm --filter @cyrano/infra run deploy \
  --context "windowsWaitingListRecipientEmail=<address>" \
  --context "awsAccountId=<account ID>" \
  --context "hostedZoneId=<hosted zone ID>" \
  --context "gitHubSubClaimPrefix=<subject prefix>" \
  --context "alertEmail=<address>" \
  --context "monthlyBudgetUsd=<whole US dollars>"
```

GitHub gives no secret back, so the values of the [repository secrets](#github)
are typed here.

Any other `cdk` command that synthesizes the app, such as `cdk diff`, takes the
same context values.

Three context values, relative to `packages/infra/`, replace the sources of the
deployment:

- `sitePath`, the site's build (default `../site/dist`).
  `-c sitePath=placeholders/site` deploys a page that says the site is coming.
- `relayServerCodePath`, the directory with the relay server's `bootstrap`
  (default `../../target/lambda/cyrano-lambda-relay-server`).
  `-c relayServerCodePath=placeholders/relay-server` deploys a placeholder that
  refuses every connection.
- `supportAppPath`, the support app's build (default `../support-app/dist`).
  `-c supportAppPath=placeholders/support-app` deploys a page that says it is
  coming.

The first deployment ran
`pnpm exec cdk bootstrap aws://ACCOUNT/REGION aws://ACCOUNT/us-east-1` first. A
new account also needs AWS Support to verify it before it may create CloudFront
distributions: open an _Account and billing_ case quoting CloudFront's error,
"Your account must be verified before you can add new CloudFront resources".

## Site and downloads

`https://cyrano.help` serves the site; `www.` redirects to it. Pages are
folders: `/it/` and `/it` serve `/it/index.html`. Its content security policy
forbids only a `<base>` element, plugins, forms that post to another origin, and
framing: it restricts no script or style, since the pages have inline scripts
and `style` attributes.

`/downloads/<file>` serves `<file>` from the root of the downloads bucket, which
deployments never touch. It is the installers' only home: the workflow of a
release tag uploads them there (`Cyrano.dmg`, `cyrano_amd64.deb`,
`CyranoSetup.exe` and versioned copies), with `releases.json`, the manifest of the releases, `SHA256SUMS` and
`appcast.xml`, Sparkle's appcast (`docs/releasing.md` describes them), and the
apt repository under `apt/`, then invalidates `/downloads/*` in the site's
distribution. CloudFront keeps them at most five minutes anyway. It does so with
the releaser role, which only the jobs of the GitHub environment `release` can
take, where only `v*` tags deploy, and which may write anything in the bucket
but read only `releases.json`, to add the release to it.

## Windows waiting list

The beta's call to action on the site's home page takes the email address of a
visitor who wants to know when Cyrano runs on Windows, and posts it, with the
page's language, to `/api/windows-waiting-list`. The site's distribution sends
that path, uncached, to a Lambda function's URL, which checks the address and
saves it in the DynamoDB table `cyrano-production-windows-waiting-list`, by
address. The form's honeypot, a hidden field named `comment`, makes the function
drop a sign-up while it answers that it worked.

Every morning at 7:00 UTC a second function emails the day's sign-ups, 500 at
most, together, through an SNS topic, to the address of the repository secret
`WINDOWS_WAITING_LIST_RECIPIENT_EMAIL`, and deletes them from the table: however
many sign-ups a day brings, a bot's included, one email reports them. The emails
are the list, and the developer deletes them once they have written to them. A
sign-up that no digest takes expires from the table after 30 days. The functions
log no address.

The topic sends a subscription email first, on the first deployment and whenever
the recipient changes. Until it is confirmed, the digest sends nothing, the
table keeps the sign-ups, and the digest function fails. An alarm on each
function emails the address of `ALERT_EMAIL` through a topic of its own, after
its own subscription email, in any hour in which the function failed: a digest
that keeps failing alerts again every morning. Confirm it from the command line,
with the token of the confirmation link, so that the unsubscribe link of every
email cannot end the subscription by accident:

```sh
aws sns confirm-subscription --profile cyrano --region eu-north-1 \
  --topic-arn <the topic's ARN> --token <the link's Token> \
  --authenticate-on-unsubscribe true
```

## Relay server

`wss://relay.cyrano.help` is the relay server of the support protocol
([`support-protocol.md`](support-protocol.md)), which the desktop app and the
support app connect to, with no authentication. API Gateway's WebSocket API, on
that domain with a regional certificate, routes every connection, disconnection
and message to one Lambda function, built from `crates/lambda-relay-server`. It
keeps the connections, the rooms they joined, the counts of requests and room
messages, and the nameplates in the DynamoDB table
`cyrano-production-relay-server`, whose items DynamoDB deletes once their
`expiresAt` has passed, and delivers through API Gateway's Management API.
DynamoDB deletes them late, by hours or days, so nameplates and rooms also keep
`expiresAtMilliseconds`, which the server checks itself. A room expires 3 hours
after a connection last joined it, by when API Gateway has ended all its
connections: an expired room that still holds some, because their ends never
reached the server, takes a joining connection alone in place of them. Each
nameplate has an item of its own, and each connection's item names the
nameplates it opened and joined: every request reads and writes only a few
items, by their keys, and none lists the nameplates or the connections, so that
nobody can make a request read much. A disconnection closes at most 17
nameplates, the one its connection opened and the 16 it may join, with a read
and a deletion each. A room is known by its ID alone, the SHA-256 of its join
token. API Gateway closes a connection after 10 minutes without messages and
after 2 hours in all, and takes frames of at most 32 KB and messages of at most
128 KB. The stage throttles everyone together to 50 messages a second, beyond
the server's own limits per connection and per room. Its log group keeps a
month; it logs no message's content.

`mise run relay-server:dev` runs the same server locally, at
`ws://localhost:8787`, with its state in memory.

## Support app

`https://support.cyrano.help` serves the support app's static files, from a
bucket that every deployment replaces, through its own distribution; any other
path than the app's files answers 404 with the app's page. Browsers keep the
files under `assets/`, named after their content, for a year, and ask again for
the others, the page first, on every visit. The app holds the helper's support
keys, so its responses carry a strict content security policy: only its own
scripts, styles and fonts, the support protocol's WebAssembly
(`'wasm-unsafe-eval'`), and connections to itself and the relay server; no
workers, frames, forms or other origins. `Permissions-Policy` allows the
microphone, which remote support sessions use, and no camera or location. The
relay server's URL is built into the app (`VITE_RELAY_URL`, Cyrano's by
default), and the policy allows the one of the stage.

## GitHub

Repository variables, from the outputs of `Cyrano-production`: `AWS_REGION` and
`SITE_DISTRIBUTION_ID`. Set each with `gh variable set <name> --body <value>`.

What names the account or its owner, and the budget, are repository secrets,
never variables: a job's log shows the value of a variable, and everyone can
read the logs of a public repository, while GitHub masks a secret wherever a log
would show it. From the outputs of `Cyrano-production`, which hold the account's
ID: `AWS_DEPLOYER_ROLE_ARN`, `AWS_RELEASER_ROLE_ARN` and
`DOWNLOADS_BUCKET_NAME`. The deployment passes these as context values, so that
the public `cdk.json` names neither the account nor its owner, nor tells what
the account costs:

- `AWS_ACCOUNT_ID`, the account's ID, as `awsAccountId`;
- `HOSTED_ZONE_ID`, the ID of the domain's Route 53 hosted zone, as
  `hostedZoneId`;
- `OIDC_SUB_CLAIM_PREFIX`, the subject prefix of the repository's GitHub OIDC
  tokens, as `gitHubSubClaimPrefix` (GitHub reserves the names that start with
  `GITHUB_`);
- `ALERT_EMAIL`, the address that gets the alerts, as `alertEmail`;
- `MONTHLY_BUDGET_USD`, the monthly cost in whole US dollars above which the
  budget emails `ALERT_EMAIL`, as `monthlyBudgetUsd`;
- `WINDOWS_WAITING_LIST_RECIPIENT_EMAIL`, the address that gets the Windows
  waiting list's sign-ups, as `windowsWaitingListRecipientEmail`.

Set each with `gh secret set <name> --body <value>`.

Private vulnerability reporting must be on, under the repository's security
settings: off by default, it is what gives the Security tab the button that
[`SECURITY.md`](../SECURITY.md) sends reporters to.

## Analytics

The analytics bucket keeps everything a year, which the privacy policy states,
in Parquet by day, under `site-requests/<yyyy>/<MM>/<dd>/`: CloudFront's
standard logging (v2) delivers the site's requests, downloads included, from
`CyranoSiteRequests-production`. They hold the date and time, the method, the
path, the status, the bytes, the referrer, the user agent, the country and the
edge result type, never the client's IP address. They are not in CloudWatch
Logs, where their log group would have to be in us-east-1, outside the European
Union.

The table `site_requests` of the Glue database `cyrano_production_analytics`
reads them, and finds the days by itself: a query names its days as
`yyyy/MM/dd`. Query them with Athena in the workgroup
`cyrano-production-analytics`, which keeps its results a day:

```sh
aws athena start-query-execution --profile cyrano --region eu-north-1 \
  --work-group cyrano-production-analytics \
  --query-string "SELECT cs_uri_stem, count(*) FROM cyrano_production_analytics.site_requests WHERE day >= '2026/12/01' GROUP BY cs_uri_stem"
```
