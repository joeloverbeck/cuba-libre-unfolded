# Does an ordinary Attack require a space?

**Yes.** For the player-controlled 26July opening on *Alberto Bayo*, entering Attack opens the funding decision. Finishing Attack requires actually executing it in at least one qualifying space. At the prepared position that space is Santiago and the price is one Resource.

## Source and interpretation

The March 2019 Living Rules describe payment per selected space and the Attack procedure in each selected space (§§3.1, 3.3.3). The third-printing 26July aid, Attack box, gives the same location and cost.
Section 2.3.4 bases the second faction’s options on what the first faction executed. Section 4.1 expressly requires a space for an accompanying Special Activity, and §2.3.5 limits a Limited Operation to one space.
Section 8.1.2 separately directs an automated faction’s handling of insufficient funds. The playbook’s opening uses Kidnap to fund an actual Terror space. The 2013 errata do not address a human player declaring an empty Operation.
[GMT rules and playbook index](https://www.gmtgames.com/p-1227-cuba-libre-5th-printing.aspx) · [Living Rules, pp. 5–8, 12](https://s3-us-west-2.amazonaws.com/gmtwebsiteassets/cuba/CL-RULES-2019-LivingRules.pdf) · [Playbook, pp. 4–5](https://gmtwebsiteassets.s3-us-west-2.amazonaws.com/cuba/CL-PLAYBOOK-2018.pdf) · [First-edition errata](https://s3-us-west-2.amazonaws.com/gmtwebsiteassets/cuba/Errata29Nov2013.pdf)

A literal reading of the location and price alone could permit selecting an empty set for an ordinary Operation.
The specific developer clarification resolves that ambiguity. In the thread “Can I do an operation in zero spaces, in order to just do the special op?”, Oerjan Ariander explains that a faction selecting and paying for no space has executed no part of a Cuba Libre Operation.
His next paragraph applies that conclusion to the proposed Government Air Strike. The premise itself also answers the ordinary Attack question. A zero-cost space where a procedure is actually executed is a different case.
GMT credits Ariander as a developer. The owner supplied the original question and the full replies. The indexed listing confirms the thread title and author.
[Cuba Libre rules forum, thread by metal_rabbit, reply by Oerjan on Aug 22](https://boardgamegeek.com/boardgame/111799/cuba-libre/forums/66) · [GMT credits](https://www.gmtgames.com/p-1227-cuba-libre-5th-printing.aspx)

## Worked decision

With zero Resources, 26July can seek a transfer. If it receives none, it can reconsider before its first Operation effect.
Declaring Attack alone cannot place its cylinder in Operation Only, confer Ambush, or make Directorio second Eligible. Passing from the opening earns 26July one Resource and leaves it Eligible.
If funded, 26July may pay one in Santiago and resolve ordinary Attack or Ambush. A failed ordinary roll still executes Attack there and earns the ordinary handoff.

Existing local zero-space policies for Terror, Rally, Assault and Construct conflict with the clarification when used to complete an Operation without executing any space. (Annotation, 2026-12-11: the owner's decision on [#563](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/563) replaced them; see [An ordinary Operation needs an executed space](../local-rule-policies.md#an-ordinary-operation-needs-an-executed-space).)
The affected play and regression evidence are tracked in [#563](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/563). The #543 implementation applies the finding to 26July Attack on card 17.

## Can a player remove the last Guerrilla after paying for Santiago?

**Selection and resolution are separate.** Section 3.3.3 checks for a friendly Guerrilla and an enemy piece when selecting the space. Ordinary resolution counts the Guerrillas then present for its die comparison. Section 4.3.2 expressly checks for an Underground Guerrilla in the selected, unresolved space when choosing Ambush. Section 1.4.1 allows a player to return its own forces while executing an Operation and illustrates doing so during Rally. The cited text gives no continuing one-Guerrilla minimum for an ordinary Attack after legal selection. [GMT Living Rules, §§1.4.1, 3.1, 3.3.3, 4.3.2](https://s3-us-west-2.amazonaws.com/gmtwebsiteassets/cuba/CL-RULES-2019-LivingRules.pdf)

The third-printing 26July player aid's Attack box distinguishes the space requirements from the resolution procedure. The worked example on playbook p.13 marks four spaces, resolves one Ambush and rolls separately in the others against their local strength. On pp.22–23 the human 26July player returns its own forces to enable an Event and later returns a Guerrilla from Las Villas to supply captured goods for an Ambush in Pinar del Río. This shows that voluntary removal can occur within that very procedure. The example keeps the attacking Guerrilla in Pinar. The 2013 errata corrects other procedures and the card-17 faction order. I found no ruling there on returning the last attacker. [GMT playbook, pp.13, 22–23](https://gmtwebsiteassets.s3-us-west-2.amazonaws.com/cuba/CL-PLAYBOOK-2018.pdf) · [GMT errata](https://s3-us-west-2.amazonaws.com/gmtwebsiteassets/cuba/Errata29Nov2013.pdf)

In the forum thread “Availability and removal during same operation clarification” (19 November 2023), PACE_UK asks about returning a Guerrilla from Oriente and immediately placing it Underground in Matanzas during Rally. Ariander confirms that play and explicitly corrects the suggestion that the Available box must first be empty. The owner supplied the question and all eight posts. This establishes that an existing supply does not bar voluntary removal. Neither that thread nor the zero-space thread addresses withdrawing the final attacker from a space already paid for. [Cuba Libre rules forum](https://boardgamegeek.com/boardgame/111799/cuba-libre/forums/66)

**Worked distinction.** If the faction pays for Santiago with a Guerrilla present and then returns every attacker before choosing ordinary resolution, each possible die face (1–6) exceeds the resulting strength of zero. It removes no enemy pieces. The separate captured-goods condition in §3.3.3 refers to rolling a 1. Under this reading a 1 still places an Available Guerrilla. Ambush is unavailable without an Underground Guerrilla. Santiago has already been selected and paid for, so the zero-space ruling does not decide this case.

**Recommendation from the printed evidence.** Protect the last legal attacker and the required Resource before selection once a voluntary removal would commit the local action. The prepared opening has no other qualifying Attack space. Under the owner's transfer and reconsideration decisions, a completed transfer stands, a promise may be refused, and an own-piece effect commits the Operation. Allowing an unfunded committing removal could leave the game with no legal continuation. This safeguard follows from combining the printed requirement to execute a space with the local commitment rule.

After payment, keep ordinary resolution available at the current strength. The competing interpretation would require a Guerrilla to remain until activation and the roll, treating selection and ordinary execution as inseparable. The rules distinguish these moments for Ambush, and I found no equivalent ordinary Attack restriction. [Living Rules, §§1.5.1, 3.1, 3.3.3, 4.3.2](https://s3-us-west-2.amazonaws.com/gmtwebsiteassets/cuba/CL-RULES-2019-LivingRules.pdf) · [Owner's funding decision, #530](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/530) · [Owner's reconsideration work, #531](https://github.com/joeloverbeck/cuba-libre-unfolded/issues/531)
