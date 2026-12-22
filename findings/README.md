# Findings for the Ownership module

Working notes for whoever edits `hidden/ownership.json`. This branch is not meant to be merged.

Each file holds wrong answers for one coding task, in the format of a `trials.rs`. `hand_in`, `inventory` and `hand_back` are the three steps of `cloakroom`, and each entry holds only that step's function. All of them compile. With the tests of 293bb38, 39 of the 45 are accepted.

`review-as-a-learner.md` and `review-of-the-facts.md` are two independent reviews of the texts and questions, both of 293bb38. The first reviewer saw no answer key and gave the key's answer to all 13 questions.

## Round 2, for eddbff2

`round-2` holds new answers by two solvers who saw only the tasks, and `review-of-the-changes.md` is a review of the texts that changed. All files are in the format of a `trials.rs`, and no title is taken in the trials of eddbff2. No right answer was rejected. Three wrong ones here are still accepted:

- `use-after-move`: "fills the template in two steps" and "turns a backslash and an n in the name into a new line"
- `hand_back`: "copies the coats that stay into a smaller list when more than half of it is empty"
