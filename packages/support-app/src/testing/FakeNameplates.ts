/** A connection to the fake relay server, as its nameplates see it. */
interface NameplateMember {
  deliver: (message: Record<string, unknown>) => void;
}

/**
 * The nameplates of the fake relay server: three digits from `007`, which pass
 * payloads between their members, keep the payloads sent before another member
 * joins, and tell the others when one closes or leaves.
 */
export default class FakeNameplates {
  #members = new Map<string, NameplateMember[]>();
  #waitingPayloads = new Map<string, string[]>();
  #nextNameplate = 7;

  open(member: NameplateMember): string {
    const nameplate = String(this.#nextNameplate++).padStart(3, "0");
    this.#members.set(nameplate, [member]);
    return nameplate;
  }

  /** Whether `member` could join: only one other member may. */
  join(nameplate: string, member: NameplateMember): boolean {
    const members = this.#members.get(nameplate);
    if (members?.length !== 1) {
      return false;
    }
    members.push(member);
    for (const payload of this.#waitingPayloads.get(nameplate) ?? []) {
      member.deliver({ type: "nameplatePayload", nameplate, payload });
    }
    this.#waitingPayloads.delete(nameplate);
    return true;
  }

  send(nameplate: string, sender: NameplateMember, payload: string): void {
    const others = (this.#members.get(nameplate) ?? []).filter(
      (member) => member !== sender,
    );
    for (const member of others) {
      member.deliver({ type: "nameplatePayload", nameplate, payload });
    }
    if (others.length === 0) {
      this.#waitingPayloads.set(nameplate, [
        ...(this.#waitingPayloads.get(nameplate) ?? []),
        payload,
      ]);
    }
  }

  close(nameplate: string, closer: NameplateMember): void {
    const members = this.#members.get(nameplate) ?? [];
    // A nameplate that is not the closer's stays, as the relay server keeps it.
    if (!members.includes(closer)) {
      return;
    }
    this.#members.delete(nameplate);
    this.#waitingPayloads.delete(nameplate);
    for (const member of members) {
      if (member !== closer) {
        member.deliver({ type: "nameplateClosed", requestId: null, nameplate });
      }
    }
  }

  /** Closes every nameplate of a member that disconnected. */
  leave(leaver: NameplateMember): void {
    for (const [nameplate, members] of this.#members) {
      if (members.includes(leaver)) {
        this.close(nameplate, leaver);
      }
    }
  }
}
