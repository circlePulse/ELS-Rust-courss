# Findings for the Borrowing module

Working notes for whoever edits `hidden/borrowing.json`, all about 10482f7. This branch is not meant to be merged.

The `.rs` files hold answers by three solvers who saw only the tasks, in the format of a `trials.rs`. No title is taken in the trials of 10482f7. Ten answers are judged wrongly or too strictly by the tests of 10482f7:

- Right, but rejected because the tests run out of time: the three answers that use threads, in `read-without-taking` (two) and `change-in-place` (one).
- Wrong, but accepted, in `read-without-taking`: the two that leave out spaces at the edges of a text in `total_length`, and the one that stops at a zero byte.
- Wrong, but accepted, in `return-what-lasts`: the two that fill in the name before the number, and the two whose `first` gives only the first word.

`review-as-a-learner.md` and `review-of-the-facts.md` are two independent reviews. The first reviewer saw no answer key and gave the key's answer to all 20 questions.

## Round 2, for 11cd9a2

`round-2` holds 23 more wrong answers and a review of the texts that changed. Three of the answers are still accepted:

- `read-without-taking`: the two that compare only a part of the length (the last two digits, or everything but the thousands)
- `return-what-lasts`: "label cuts the name at 500 letters"
