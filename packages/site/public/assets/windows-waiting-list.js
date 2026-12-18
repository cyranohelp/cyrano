/*
 * The Windows waiting list's forms: each sends its address, with the page's
 * language, to the form's action, and sets the form's `data-state`, which the
 * stylesheet turns into what the form shows: `invalid` for an address the
 * browser or the function refuses, `sending`, `failed`, and `joined`, with the
 * address written into the box that says so. The texts are the page's.
 */
(() => {
  for (const form of document.querySelectorAll(".windows-waiting-list")) {
    const emailInput = form.querySelector('input[name="email"]');
    const emailOutput = form.querySelector(".windows-waiting-list-email");
    const joinedBox = form.querySelector(".windows-waiting-list-joined");
    // The form shows its own message in place of the browser's bubble.
    form.noValidate = true;
    const showState = (state) => {
      form.dataset.state = state;
      if (state === "invalid") {
        emailInput.setAttribute("aria-invalid", "true");
      } else {
        emailInput.removeAttribute("aria-invalid");
      }
    };
    emailInput.addEventListener("input", () => {
      if (form.dataset.state !== "sending") {
        showState("ready");
      }
    });
    form.addEventListener("submit", async (event) => {
      event.preventDefault();
      if (form.dataset.state === "sending") {
        return;
      }
      emailInput.value = emailInput.value.trim();
      if (!emailInput.checkValidity()) {
        showState("invalid");
        emailInput.focus();
        return;
      }
      showState("sending");
      try {
        const response = await fetch(form.action, {
          method: "POST",
          body: new URLSearchParams(new FormData(form)),
        });
        if (response.status === 400) {
          showState("invalid");
          emailInput.focus();
          return;
        }
        if (!response.ok) {
          showState("failed");
          return;
        }
        emailOutput.textContent = emailInput.value;
        showState("joined");
        joinedBox.focus();
      } catch {
        // The network failed, or the browser is offline.
        showState("failed");
      }
    });
  }
})();
