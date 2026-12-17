- An agent the machine took up again after its Agora restarted can ask you questions (`ask_person`, `my_questions`) and use the card
  desk again; before, those calls failed with a bare error until the agent's session reconnected.
- A project's leader's questions reach your Telegram even when its role is not bound to its current run (as after a restart).
- Your answer to an agent's question, or a message you write to it, wakes the agent; a project's leader also wakes for its team's
  messages.
