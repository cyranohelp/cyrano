# 1. The guidance model keeps one conversation per AI support session

Decided: 2026-12-02

Each AI support session is one conversation with the guidance model. Every query
adds a screenshot and what followed the model's last answer, and the model sees
all its earlier answers, reasoning and screenshots. It can then judge whether a
step worked and what it meant to do next. Later AI support sessions get only
what the memory keeps of it: the user's requests, how it ended and the model's
short summary.

Rejected: a stateless call per screenshot with a summary of the given steps,
simpler and smaller, but the model lost its plan and the screens before.

Revisit if AI support sessions grow long enough that the resent conversation
costs too much or exceeds the models' context.

## Details for agents

- The AI support session owns the conversation's lifetime: it starts one at its
  first query (`GuidanceModel::start_conversation`), sends each query to it, and
  drops it when it ends.
- A query carries a `QueryReason` and a screenshot. The first states the request
  and the additional instructions; later ones a step's outcome, the end of a
  wait or, after an indication, a follow-up question or an accepted suggested
  action's request. The AI support session keeps only counts of its steps, for
  the step numbers and limit; the steps are neither kept nor sent.
- OpenAI keeps the conversation: every query is a Responses request with
  `store: true` that continues the previous response by its ID, so the model's
  reasoning carries over without being resent. Once dropped and its queries
  finished, the desktop app's conversation deletes its responses, with a
  provider key or through the server (ADR 3). Their IDs wait in a private file
  until deleted: the next start deletes what a quit or a crash left. The server
  keeps none.
- Gemini keeps nothing: the desktop app's conversation keeps the turns, each
  model turn with its signed reasoning, and sends them all with each query.
  Nothing is deleted at Gemini, and nothing expires.
- A response that OpenAI no longer keeps is refused as `conversation_expired`,
  and the AI support session ends on a problem that asks the user to ask again,
  never restarting the conversation: the model would have lost its plan and the
  screens before.
- A query joins the conversation only once its answer parses: the next query
  continues the last response with a valid answer, so a failed query leaves the
  conversation unchanged and a retry sends the same reason again. A refusal
  becomes "cannot help".
- Every answer carries a session summary, the model's bounded note of the AI
  support session, rewritten each time. The memory (`cyrano-memory`) keeps each
  memory record for the memory period: the user's requests and the ending, which
  the desktop app writes, the last summary and, if asked, the conversation. A
  first query carries all but the conversations, newest first, at most 20, with
  ages, labelled as past, never as instructions. The model writes only the
  summary: a store it wrote freely would carry a screen's injected instructions
  into every later AI support session.
- Every screenshot is kept. An AI support session has at most 25 steps and 5
  waits in a row, which fits every model's context.
