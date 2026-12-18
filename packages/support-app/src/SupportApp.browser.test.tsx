import "./supportApp.css";
import { expect, it, vi } from "vitest";
import { render } from "vitest-browser-react";
import { page } from "vitest/browser";
import SavedNames from "./app/SavedNames.ts";
import { SupportKey } from "./generated/support-wasm/cyrano_support_wasm.js";
import SupportApp from "./SupportApp.tsx";
import FakeDesktopApp from "./testing/FakeDesktopApp.ts";
import FakeRelayServer from "./testing/FakeRelayServer.ts";
import pairAsDesktopApp from "./testing/pairAsDesktopApp.ts";
import toneMicrophone from "./testing/toneMicrophone.ts";

it("offers to save the support key that the desktop app gives by pairing with the code", async () => {
  // Setup SUT
  localStorage.clear();
  const fakeRelayServer = new FakeRelayServer();
  await render(
    <SupportApp
      savedNames={new SavedNames()}
      relayUrl="ws://relay.test"
      openSocket={fakeRelayServer.openSocket}
    />,
  );
  const supportKey = SupportKey.generate();
  const { pairingCode } = pairAsDesktopApp(fakeRelayServer, supportKey, "Rosa");

  // Exercise
  await page.getByRole("button", { name: "I have a code" }).click();
  await page.getByLabelText("The code").fill(pairingCode);
  await page.getByRole("button", { name: "Next" }).click();

  // Verify
  await expect
    .element(page.getByLabelText("Key"))
    .toHaveValue(supportKey.toText());
});

it("asks for the key of the saved name chosen, with that name filled in", async () => {
  // Setup SUT
  localStorage.clear();
  const savedNames = new SavedNames();
  savedNames.add("Rosa");
  savedNames.add("Marco");
  await render(
    <SupportApp
      savedNames={savedNames}
      relayUrl="ws://relay.test"
      openSocket={new FakeRelayServer().openSocket}
    />,
  );

  // Exercise
  await page.getByRole("button", { name: "Marco" }).click();

  // Verify
  await expect.element(page.getByLabelText("Person")).toHaveValue("Marco");
});

it("shows the user's photo saved beside their name in the list of saved names", async () => {
  // Setup SUT
  localStorage.clear();
  const savedNames = new SavedNames();
  savedNames.add("Rosa");
  savedNames.setUserPhoto("Rosa", "_9j_4A");

  // Exercise
  await render(
    <SupportApp
      savedNames={savedNames}
      relayUrl="ws://relay.test"
      openSocket={new FakeRelayServer().openSocket}
    />,
  );

  // Verify
  await expect
    .poll(() =>
      page
        .getByRole("button", { name: "Rosa" })
        .element()
        .querySelector("img")
        ?.getAttribute("src"),
    )
    .toMatch(/^blob:/u);
});

it("keeps the user's photo that pairing gives beside their name", async () => {
  // Setup SUT
  localStorage.clear();
  const fakeRelayServer = new FakeRelayServer();
  const savedNames = new SavedNames();
  await render(
    <SupportApp
      savedNames={savedNames}
      relayUrl="ws://relay.test"
      openSocket={fakeRelayServer.openSocket}
    />,
  );
  const { pairingCode } = pairAsDesktopApp(
    fakeRelayServer,
    SupportKey.generate(),
    "Rosa",
    "_9j_4A",
  );

  // Exercise
  await page.getByRole("button", { name: "I have a code" }).click();
  await page.getByLabelText("The code").fill(pairingCode);
  await page.getByRole("button", { name: "Next" }).click();
  await page
    .getByRole("button", { name: "Save in the password manager" })
    .click();
  await page.getByRole("button", { name: "Next" }).click();

  // Verify
  expect(savedNames.list()).toEqual([{ name: "Rosa", userPhoto: "_9j_4A" }]);
});

it("shows the user's saved photo on the waiting page before their desktop app sends it", async () => {
  // Setup SUT
  localStorage.clear();
  const savedNames = new SavedNames();
  savedNames.add("Rosa");
  savedNames.setUserPhoto("Rosa", "_9j_4A");
  const screen = await render(
    <SupportApp
      savedNames={savedNames}
      relayUrl="ws://relay.test"
      openSocket={new FakeRelayServer().openSocket}
    />,
  );
  await page.getByRole("button", { name: "Rosa" }).click();

  // Exercise
  await page.getByLabelText("Key").fill(SupportKey.generate().toText());
  await page.getByRole("button", { name: "Unlock" }).click();

  // Verify
  await expect
    .element(page.getByRole("heading", { name: "Help Rosa", exact: true }))
    .toBeVisible();
  expect(
    screen.container.querySelector("main img")?.getAttribute("src"),
  ).toMatch(/^blob:/u);
});

it("shows the user's saved photo in the header before their desktop app sends it", async () => {
  // Setup SUT
  localStorage.clear();
  const savedNames = new SavedNames();
  savedNames.add("Rosa");
  savedNames.setUserPhoto("Rosa", "_9j_4A");
  const screen = await render(
    <SupportApp
      savedNames={savedNames}
      relayUrl="ws://relay.test"
      openSocket={new FakeRelayServer().openSocket}
    />,
  );
  await page.getByRole("button", { name: "Rosa" }).click();

  // Exercise
  await page.getByLabelText("Key").fill(SupportKey.generate().toText());
  await page.getByRole("button", { name: "Unlock" }).click();

  // Verify
  await expect
    .element(page.getByRole("banner").getByText("Helping Rosa"))
    .toBeVisible();
  expect(
    screen.container.querySelector("header img.portrait")?.getAttribute("src"),
  ).toMatch(/^blob:/u);
});

it("saves the new photo that the user's desktop app sends in place of the one before", async () => {
  // Setup SUT
  localStorage.clear();
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const fakeDesktopApp = new FakeDesktopApp();
  fakeDesktopApp.joinRoom(fakeRelayServer, supportKey);
  const savedNames = new SavedNames();
  savedNames.add("Rosa");
  savedNames.setUserPhoto("Rosa", "_9j_4A");
  await render(
    <SupportApp
      savedNames={savedNames}
      relayUrl="ws://relay.test"
      openSocket={fakeRelayServer.openSocket}
    />,
  );
  await page.getByRole("button", { name: "Rosa" }).click();
  await page.getByLabelText("Key").fill(supportKey.toText());
  await page.getByRole("button", { name: "Unlock" }).click();
  await expect.element(page.getByText("Connected")).toBeVisible();

  // Exercise
  fakeDesktopApp.sendToSupportApp({
    type: "open",
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    helperCallId: "SGVscGVyQ2FsbC1pZC0wMQ",
    userName: "Rosa",
    userPhoto: "_9j_4Q",
  });

  // Verify
  await expect.poll(() => savedNames.userPhoto("Rosa")).toBe("_9j_4Q");
});

it("forgets the saved photo when the user's desktop app sends none", async () => {
  // Setup SUT
  localStorage.clear();
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const fakeDesktopApp = new FakeDesktopApp();
  fakeDesktopApp.joinRoom(fakeRelayServer, supportKey);
  const savedNames = new SavedNames();
  savedNames.add("Rosa");
  savedNames.setUserPhoto("Rosa", "_9j_4A");
  await render(
    <SupportApp
      savedNames={savedNames}
      relayUrl="ws://relay.test"
      openSocket={fakeRelayServer.openSocket}
    />,
  );
  await page.getByRole("button", { name: "Rosa" }).click();
  await page.getByLabelText("Key").fill(supportKey.toText());
  await page.getByRole("button", { name: "Unlock" }).click();
  await expect.element(page.getByText("Connected")).toBeVisible();

  // Exercise
  fakeDesktopApp.sendToSupportApp({
    type: "open",
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    helperCallId: "SGVscGVyQ2FsbC1pZC0wMQ",
    userName: "Rosa",
  });

  // Verify
  await expect.poll(() => savedNames.userPhoto("Rosa")).toBeNull();
});

it("names the user in the header as their desktop app names them", async () => {
  // Setup SUT
  localStorage.clear();
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const fakeDesktopApp = new FakeDesktopApp();
  fakeDesktopApp.joinRoom(fakeRelayServer, supportKey);
  await render(
    <SupportApp
      savedNames={new SavedNames()}
      relayUrl="ws://relay.test"
      openSocket={fakeRelayServer.openSocket}
    />,
  );
  await page.getByRole("button", { name: "I already have a key" }).click();
  await page.getByLabelText("Person").fill("Grandma");
  await page.getByLabelText("Key").fill(supportKey.toText());
  await page.getByRole("button", { name: "Unlock" }).click();
  await expect.element(page.getByText("Connected")).toBeVisible();

  // Exercise
  fakeDesktopApp.sendToSupportApp({
    type: "open",
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    helperCallId: "SGVscGVyQ2FsbC1pZC0wMQ",
    userName: "Rosa Bianchi",
  });

  // Verify
  await expect
    .element(page.getByRole("banner").getByText("Helping Rosa Bianchi"))
    .toBeVisible();
});

it("forgets the saved name and its user's photo that the helper removes", async () => {
  // Setup SUT
  localStorage.clear();
  const savedNames = new SavedNames();
  savedNames.add("Rosa");
  savedNames.setUserPhoto("Rosa", "_9j_4A");
  savedNames.add("Marco");
  await render(
    <SupportApp
      savedNames={savedNames}
      relayUrl="ws://relay.test"
      openSocket={new FakeRelayServer().openSocket}
    />,
  );

  // Exercise
  await page.getByRole("button", { name: "Rosa" }).click();
  await page.getByRole("button", { name: "Remove from the list" }).click();
  await page.getByRole("button", { name: "Remove", exact: true }).click();

  // Verify
  expect(new SavedNames().list()).toEqual([{ name: "Marco", userPhoto: null }]);
});

it("lists the saved names left on the start page once the helper removes one", async () => {
  // Setup SUT
  localStorage.clear();
  const savedNames = new SavedNames();
  savedNames.add("Rosa");
  savedNames.add("Marco");
  await render(
    <SupportApp
      savedNames={savedNames}
      relayUrl="ws://relay.test"
      openSocket={new FakeRelayServer().openSocket}
    />,
  );

  // Exercise
  await page.getByRole("button", { name: "Rosa" }).click();
  await page.getByRole("button", { name: "Remove from the list" }).click();
  await page.getByRole("button", { name: "Remove", exact: true }).click();

  // Verify
  await expect
    .element(page.getByRole("list").getByRole("button", { name: "Marco" }))
    .toBeVisible();
  await expect
    .element(page.getByRole("button", { name: "Rosa" }))
    .not.toBeInTheDocument();
});

it("shows the two ways in when the helper adds someone new", async () => {
  // Setup SUT
  localStorage.clear();
  const savedNames = new SavedNames();
  savedNames.add("Rosa");
  await render(
    <SupportApp
      savedNames={savedNames}
      relayUrl="ws://relay.test"
      openSocket={new FakeRelayServer().openSocket}
    />,
  );

  // Exercise
  await page.getByRole("button", { name: "Add someone new" }).click();

  // Verify
  await expect
    .element(page.getByRole("heading"))
    .toHaveTextContent("Help someone who uses Cyrano");
});

it("goes back from the two ways in to the saved names", async () => {
  // Setup SUT
  localStorage.clear();
  const savedNames = new SavedNames();
  savedNames.add("Rosa");
  await render(
    <SupportApp
      savedNames={savedNames}
      relayUrl="ws://relay.test"
      openSocket={new FakeRelayServer().openSocket}
    />,
  );
  await page.getByRole("button", { name: "Add someone new" }).click();

  // Exercise
  await page.getByRole("button", { name: "Back" }).click();

  // Verify
  await expect
    .element(page.getByRole("heading"))
    .toHaveTextContent("Who do you want to help?");
});

it("goes back from the code to the two ways in, where the helper chose it", async () => {
  // Setup SUT
  localStorage.clear();
  const savedNames = new SavedNames();
  savedNames.add("Rosa");
  await render(
    <SupportApp
      savedNames={savedNames}
      relayUrl="ws://relay.test"
      openSocket={new FakeRelayServer().openSocket}
    />,
  );
  await page.getByRole("button", { name: "Add someone new" }).click();
  await page.getByRole("button", { name: "I have a code" }).click();

  // Exercise
  await page.getByRole("button", { name: "Back" }).click();

  // Verify
  await expect
    .element(page.getByRole("heading"))
    .toHaveTextContent("Help someone who uses Cyrano");
});

it("pushes the saved names out as the two ways in come in", async () => {
  // Setup SUT
  localStorage.clear();
  const savedNames = new SavedNames();
  savedNames.add("Rosa");
  await render(
    <SupportApp
      savedNames={savedNames}
      relayUrl="ws://relay.test"
      openSocket={new FakeRelayServer().openSocket}
    />,
  );

  // Exercise
  await page.getByRole("button", { name: "Add someone new" }).click();

  // Verify
  const titles = [...document.querySelectorAll(".key-pages .title")].map(
    (title) => title.textContent,
  );
  expect(titles).toEqual([
    "Who do you want to help?",
    "Help someone who uses Cyrano",
  ]);
});

it("leaves only the two ways in once the push ends", async () => {
  // Setup SUT
  localStorage.clear();
  const savedNames = new SavedNames();
  savedNames.add("Rosa");
  await render(
    <SupportApp
      savedNames={savedNames}
      relayUrl="ws://relay.test"
      openSocket={new FakeRelayServer().openSocket}
    />,
  );

  // Exercise
  await page.getByRole("button", { name: "Add someone new" }).click();

  // Verify
  await vi.waitFor(() => {
    const titles = [...document.querySelectorAll(".key-pages .title")].map(
      (title) => title.textContent,
    );
    expect(titles).toEqual(["Help someone who uses Cyrano"]);
  });
});

it("sends the user's desktop app a helper call when the helper calls the user", async () => {
  // Setup SUT
  localStorage.clear();
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const fakeDesktopApp = new FakeDesktopApp();
  fakeDesktopApp.joinRoom(fakeRelayServer, supportKey);
  await render(
    <SupportApp
      savedNames={new SavedNames()}
      relayUrl="ws://relay.test"
      openSocket={fakeRelayServer.openSocket}
      openMicrophone={() => Promise.resolve(toneMicrophone())}
    />,
  );
  await page.getByRole("button", { name: "I already have a key" }).click();
  await page.getByLabelText("Person").fill("Rosa");
  await page.getByLabelText("Key").fill(supportKey.toText());
  await page.getByRole("button", { name: "Unlock" }).click();
  await expect.element(page.getByText("Connected")).toBeVisible();

  // Exercise
  await page.getByRole("button", { name: "Call Rosa" }).click();

  // Verify
  await expect
    .poll(() => fakeDesktopApp.sentContents.map((content) => content.type))
    .toEqual(["call"]);
});

it("shows that the helper call rings once the user's desktop app says so", async () => {
  // Setup SUT
  localStorage.clear();
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const fakeDesktopApp = new FakeDesktopApp();
  fakeDesktopApp.joinRoom(fakeRelayServer, supportKey);
  await render(
    <SupportApp
      savedNames={new SavedNames()}
      relayUrl="ws://relay.test"
      openSocket={fakeRelayServer.openSocket}
      openMicrophone={() => Promise.resolve(toneMicrophone())}
    />,
  );
  await page.getByRole("button", { name: "I already have a key" }).click();
  await page.getByLabelText("Person").fill("Rosa");
  await page.getByLabelText("Key").fill(supportKey.toText());
  await page.getByRole("button", { name: "Unlock" }).click();
  await expect.element(page.getByText("Connected")).toBeVisible();
  await page.getByRole("button", { name: "Call Rosa" }).click();
  await expect
    .poll(() => fakeDesktopApp.sentContents.map((content) => content.type))
    .toContain("call");

  // Exercise
  fakeDesktopApp.sendAboutHelperCall("ringing");

  // Verify
  await expect
    .element(page.getByRole("status"))
    .toHaveTextContent("Ringing on Rosa’s computer");
});

it("sends the user's desktop app a hang-up when the helper hangs up", async () => {
  // Setup SUT
  localStorage.clear();
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const fakeDesktopApp = new FakeDesktopApp();
  fakeDesktopApp.joinRoom(fakeRelayServer, supportKey);
  await render(
    <SupportApp
      savedNames={new SavedNames()}
      relayUrl="ws://relay.test"
      openSocket={fakeRelayServer.openSocket}
      openMicrophone={() => Promise.resolve(toneMicrophone())}
    />,
  );
  await page.getByRole("button", { name: "I already have a key" }).click();
  await page.getByLabelText("Person").fill("Rosa");
  await page.getByLabelText("Key").fill(supportKey.toText());
  await page.getByRole("button", { name: "Unlock" }).click();
  await expect.element(page.getByText("Connected")).toBeVisible();
  await page.getByRole("button", { name: "Call Rosa" }).click();
  await expect
    .poll(() => fakeDesktopApp.sentContents.map((content) => content.type))
    .toContain("call");

  // Exercise
  await page.getByRole("button", { name: "Cancel" }).click();

  // Verify
  await expect
    .poll(() => fakeDesktopApp.sentContents.at(-1))
    .toEqual({ type: "hangUp", helperCallId: fakeDesktopApp.helperCallId });
});

it("goes back to the waiting page when the helper hangs up", async () => {
  // Setup SUT
  localStorage.clear();
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const fakeDesktopApp = new FakeDesktopApp();
  fakeDesktopApp.joinRoom(fakeRelayServer, supportKey);
  await render(
    <SupportApp
      savedNames={new SavedNames()}
      relayUrl="ws://relay.test"
      openSocket={fakeRelayServer.openSocket}
      openMicrophone={() => Promise.resolve(toneMicrophone())}
    />,
  );
  await page.getByRole("button", { name: "I already have a key" }).click();
  await page.getByLabelText("Person").fill("Rosa");
  await page.getByLabelText("Key").fill(supportKey.toText());
  await page.getByRole("button", { name: "Unlock" }).click();
  await expect.element(page.getByText("Connected")).toBeVisible();
  await page.getByRole("button", { name: "Call Rosa" }).click();
  await expect
    .poll(() => fakeDesktopApp.sentContents.map((content) => content.type))
    .toContain("call");

  // Exercise
  await page.getByRole("button", { name: "Cancel" }).click();

  // Verify
  await expect
    .element(page.getByRole("heading", { name: "Help Rosa", exact: true }))
    .toBeVisible();
});

it("shows that the user declined the helper call when their desktop app says so", async () => {
  // Setup SUT
  localStorage.clear();
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const fakeDesktopApp = new FakeDesktopApp();
  fakeDesktopApp.joinRoom(fakeRelayServer, supportKey);
  await render(
    <SupportApp
      savedNames={new SavedNames()}
      relayUrl="ws://relay.test"
      openSocket={fakeRelayServer.openSocket}
      openMicrophone={() => Promise.resolve(toneMicrophone())}
    />,
  );
  await page.getByRole("button", { name: "I already have a key" }).click();
  await page.getByLabelText("Person").fill("Rosa");
  await page.getByLabelText("Key").fill(supportKey.toText());
  await page.getByRole("button", { name: "Unlock" }).click();
  await expect.element(page.getByText("Connected")).toBeVisible();
  await page.getByRole("button", { name: "Call Rosa" }).click();
  await expect
    .poll(() => fakeDesktopApp.sentContents.map((content) => content.type))
    .toContain("call");

  // Exercise
  fakeDesktopApp.sendAboutHelperCall("declined");

  // Verify
  await expect
    .element(
      page.getByRole("heading", { name: "Rosa cannot answer right now" }),
    )
    .toBeVisible();
});

it("joins at once the remote support session that answers the helper call", async () => {
  // Setup SUT
  localStorage.clear();
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const fakeDesktopApp = new FakeDesktopApp();
  fakeDesktopApp.joinRoom(fakeRelayServer, supportKey);
  await render(
    <SupportApp
      savedNames={new SavedNames()}
      relayUrl="ws://relay.test"
      openSocket={fakeRelayServer.openSocket}
      openMicrophone={() => Promise.resolve(toneMicrophone())}
    />,
  );
  await page.getByRole("button", { name: "I already have a key" }).click();
  await page.getByLabelText("Person").fill("Rosa");
  await page.getByLabelText("Key").fill(supportKey.toText());
  await page.getByRole("button", { name: "Unlock" }).click();
  await expect.element(page.getByText("Connected")).toBeVisible();
  await page.getByRole("button", { name: "Call Rosa" }).click();
  await expect
    .poll(() => fakeDesktopApp.sentContents.map((content) => content.type))
    .toContain("call");

  // Exercise
  fakeDesktopApp.sendToSupportApp({
    type: "open",
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    userName: "Rosa",
    helperCallId: fakeDesktopApp.helperCallId,
  });

  // Verify
  await expect
    .poll(() => fakeDesktopApp.sentContents)
    .toContainEqual({
      type: "ready",
      remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    });
});

it("does not join the remote support session that answers another device's helper call", async () => {
  // Setup SUT
  localStorage.clear();
  const fakeRelayServer = new FakeRelayServer();
  const supportKey = SupportKey.generate();
  const fakeDesktopApp = new FakeDesktopApp();
  fakeDesktopApp.joinRoom(fakeRelayServer, supportKey);
  await render(
    <SupportApp
      savedNames={new SavedNames()}
      relayUrl="ws://relay.test"
      openSocket={fakeRelayServer.openSocket}
      openMicrophone={() => Promise.resolve(toneMicrophone())}
    />,
  );
  await page.getByRole("button", { name: "I already have a key" }).click();
  await page.getByLabelText("Person").fill("Rosa");
  await page.getByLabelText("Key").fill(supportKey.toText());
  await page.getByRole("button", { name: "Unlock" }).click();
  await expect.element(page.getByText("Connected")).toBeVisible();
  await page.getByRole("button", { name: "Call Rosa" }).click();
  await expect
    .poll(() => fakeDesktopApp.sentContents.map((content) => content.type))
    .toContain("call");

  // Exercise
  fakeDesktopApp.sendToSupportApp({
    type: "open",
    remoteSupportSessionId: "U2Vzc2lvbi1pZGVudC0wMQ",
    helperCallId: "SGVscGVyQ2FsbC1pZC0wMQ",
    userName: "Rosa Bianchi",
  });
  // The open's name shows once the support app has handled it.
  await expect
    .element(page.getByRole("banner").getByText("Helping Rosa Bianchi"))
    .toBeVisible();

  // Verify
  expect(fakeDesktopApp.sentContents.map((content) => content.type)).toEqual([
    "call",
  ]);
});
