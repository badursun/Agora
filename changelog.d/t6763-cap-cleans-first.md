- A start over the cap on the node's worktree folder now lets the node's clean-up run first, for up to 20 seconds, and is refused only
  if that did not free enough, instead of being refused at once (ADR-0064 decision 6, t-6763).
