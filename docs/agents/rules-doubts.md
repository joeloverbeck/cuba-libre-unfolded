# Rules doubts

Work through these steps before you put a rules question to the owner, recommend an answer to one, or adopt a [local policy](../local-rule-policies.md). They hold in triage, in implementation and after a merge alike. In #561 the agent recommended one limit stricter than the rules and adopted another without step 2, and the owner's decision on the first was reversed the same day (#737).

1. **List the readings.** Write down each reading of the game's rules that the request or your recommendation rests on, with the words that settle it: the pinned rules text (`scripts/rules-text`), another official text or a designer's answer, opened in this session. A reading without such words is a **doubt**, and so is any you would label "this build's reading". A summary settles nothing, whether an earlier ticket's or a search result's, and neither does a saved file you have not opened: #560's triage called the threads already supplied, and the saved copies held only "Unauthorized".

2. **Read the precedent.** Find how this build already plays the same rule on every other card: search [seat.md](seat.md) for the choice's action, such as `` grep -nE '[`:]transfer`' docs/agents/seat.md ``. The `<revision>:` row lists every place that offers it, and the paragraphs say who holds it on each card. Then read the tests of each card named. A card that plays the rule differently belongs in the question, with what it does. It also bears on the cost, because that card has built the behaviour once. #561's recommendation argued against "giving transfer controls to a faction that isn't the one deciding", and card 19 did so already.

3. **Research every doubt.** Look at official texts, then designers' answers and published discussion, found by web search. [rulespal.com](https://www.rulespal.com/cuba-libre/faq) summarises BoardGameGeek threads question by question and links each one. It covers sister games too, whose rules often share the wording: put `andean-abyss`, `a-distant-plain`, `fire-in-the-lake`, `liberty-or-death`, `falling-sky` or `colonial-twilight` in place of `cuba-libre`. Its answers are summaries, so they lead to the words and do not settle a reading.

4. **Ask for what you cannot open.** BoardGameGeek refuses agents. Give the owner direct links in order of importance, with what each should settle, and wait for the text they paste. Save it word for word under `local/verification/`, and note any page that is missing.

5. **Recommend.** Quote what the research found for each answer. The rules text outranks a forum post. Say which part is this build's reading, and what you did not read.

Done when each other card that plays the rule is named with how it plays it, or the search found none; and each reading has its settling words, or the owner has it as a doubt, with what the research and any pasted thread say.
