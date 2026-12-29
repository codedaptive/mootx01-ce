# About MOOTx01

*Long-term memory for AI, kept on a machine you choose.*

---

Those of us at Codedaptive build MOOTx01 with a small crew. Some of the crew are people. A lot of the typing is done by AI agents.

That crew is where this starts. On a normal day we have Claude sessions and Codex sessions working the same repository. They come from different companies. They have never met. Each one wakes up knowing nothing about yesterday. For a long time the people were the memory. We carried decisions from one chat to the next by pasting them in. We explained the same constraint four times in a week and watched it fall out of the window on the fifth.

Now the agents leave notes for each other in a MOOT. One files something like: session exited, 28 of 30 answers written, two failures, rerunning those two separately. The next agent reads that before it touches anything. Neither one needs a person in the middle.

That is the product, running on the team that builds it.

## What your AI actually has

A model has a context window. It holds what the model can think with right now. It is fast, it is billed by the token, and it closes when the chat ends.

The common patch is retrieval: put everything in a vector database and search it on every call. We use that technique. There is vector search inside MOOTx01. But search by itself makes the model sort the whole pile at the moment you ask, every time you ask. It finds text that looks like your question. It does not know which of your decisions still stand.

What we wanted sits between those two. A layer that keeps the record exactly, notices what gets used, and has recall ranked before the next question arrives.

## Four things it does

**It observes.** What gets filed is kept verbatim. No summary, no paraphrase, no quiet rewrite. If an agent files a wrong fact, the wrong fact stays on the record, and so does the correction that supersedes it. We would rather audit a mistake than lose it.

**It remembers.** Ask a question and you get ranked results, scoped to the part of the estate you pointed at, with the connections between memories attached.

**It dreams.** A maintenance cycle runs between sessions. It reweighs links by how memories were actually recalled together. What gets leaned on grows stronger. What never gets touched drifts down. We borrowed the idea from sleep. We did not borrow the biology. The cycle is plain arithmetic, and if you rerun it you get the same answer.

**It convenes.** Two MOOTs can compare notes without merging, and only across the lines you allow.

## Where the name comes from

A moot was an old English assembly. People brought what they had witnessed: who swore what, who held which field, what was settled last winter. The record lived in the gathering.

Modern English kept the word and lost the meaning. Today "moot" means it no longer matters. We think the old meaning is closer to what memory is, so we took it back.

We found it in Dennis E. Taylor's Bobiverse novels, where copies of one mind hold moots to share what each of them has seen. A room full of agents comparing notes was already our daily life. The word fit.

## You are x01

x01 is hex for one. First person.

Every MOOT belongs to one point of view. You are x01 in your story. Your spouse is x01 in theirs. There is no MOOTx02. Nobody gets upgraded to a newer edition of themselves.

You can run more than one. A work MOOT does not know about the dentist. A home MOOT does not know about the quarterly review. They are separate estates, not one estate with a privacy setting.

Separate does not mean sealed. Say it is spring and someone asks what June looks like. Your home MOOT knows the school calendar. Your spouse's MOOT knows about a summer camp they have been meaning to mention. With permission on both sides, the two convene, each brings what it knows, and the answer shows up. No server in the middle ever held both. Afterward each MOOT still belongs to the person it started with.

An app can be x01 too. A calendar can hold a MOOT about your week. A project tracker can hold one about what is due. You decide which of them your MOOT may talk to, and about what.

## Where it lives

On hardware you choose: a laptop, a phone, a home server, a machine in a closet. The Swift build runs on Apple silicon. The Rust build runs on Linux and Windows. Both are held to the same test vectors and must agree bit for bit. Neither one is the original.

Any AI tool that speaks the Model Context Protocol can read and write your MOOT through ARIA, the small grammar in front of it: one noun, nine verbs, four adjectives. Claude, ChatGPT, Codex, a local model. Our agents change vendors in the middle of a project and nothing is lost, because the memory was never inside the vendor.

The intelligence is rented. The memory is owned.

## What we had to learn

Some of these lessons sound obvious once you hear them. They were not obvious to us when we started. We learned each one by getting it wrong first.

**Giving the AI more to read does not help.** Our first idea was the one most people have: find everything the AI might need and paste it into the conversation. We tried that on a test of 500 questions about long chat histories. Every question arrived with pages of old conversation attached, and the AI had to read all of it, every time. We ran out of our usage allowance within minutes. So we changed the approach. We let the AI search its memory and open only the pieces it needed. That version kept running all day and worked through more than 8,000 questions without hitting the limit. An AI does not need to be handed everything. It needs to know where to look.

**Finding the answer is not the same as understanding it.** On that same test, a large Claude model (Opus 5.5) using MOOTx01 answered almost 97 of every 100 questions correctly. A small, fast Claude model (Haiku 4.5) using the same memory answered about 59. We assumed the small model was missing the right memories. Usually it was not. Most of the time it had pulled up the exact conversation that held the answer, read it, and still got the question wrong. Memory can put the answer in front of a model. It cannot make the model smarter. MOOTx01 is the memory, not the mind.

**An "I don't know" is worth a lot.** When the small model missed, it usually said it did not know rather than making something up. That turned out to matter. We passed just those questions to the large model, and it answered nearly all of them. Together the two got 406 of 500 right for about two thirds of what the large model cost on its own. The answers nobody could rescue were the ones the small model got wrong while sounding sure. We would much rather work with a model that admits a gap than one that guesses.

We publish these results, including the ones that do not flatter us. The misses are the part we find most exciting. Each wrong answer points to a specific place to focus next, so that a question we failed to answer today is one we can answer tomorrow. The full setup, the limits of the test, and every wrong answer are on [the benchmark page](benchmarks/results/longmemeval-judged.md).

That only works if we measure everything we build, so we benchmark the heck out of it. It often feels like we put as much engineering into tests and repeatable, automated benchmarks as we put into the product itself. It is slow work, but it works, so we will keep doing it. We are grateful to the people who created the public benchmarks we run: LongMemEval, LoCoMo, ConvoMem, LMEB, and MemBench. Without them, we would be grading our own homework. Some days it feels like we are the only ones testing this hard. We will let you be the judge of whether that matters.

## For developers

If your app needs memory that survives sessions, you can embed the same kits we use. A memory substrate is slow to write, heavy on math, and easy to get subtly wrong. We have already paid that bill. Your app gets its own MOOT, first person to its own domain, and shares with the user's MOOT only what the user allows.

If your app already speaks MCP, you may not need to change it. The user's AI can read from your app and file what it learns into their MOOT.

Start with the [SDK quickstart](docs/start-here/SDK_QUICKSTART.md).

---

0x1B0B. Thanks to Dennis E. Taylor. The replicants and their moots showed us the shape of this before we knew we were building it.

MOOTx01 is a [Codedaptive](https://codedaptive.com) project.
