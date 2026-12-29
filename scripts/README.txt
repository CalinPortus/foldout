foldout, proof of concept
=========================

Start
  1. Copy this whole folder to the Windows disk (for instance in Documents).
  2. Double-click foldout-viewer.exe.
  3. Pick a proof in the list.

Find your way
  - Click a step: its statement shows on the right.
  - Click the + of a step: show what it uses.
  - Click a blue name in a reading: open its entry.
    The names of the Lean library open too: they are underlined when the mouse is over them.
  - Leave the mouse on a sign (‖, ∑, μHE[) or on a name: a tooltip says what it stands for.
    In the reading, in the Lean statement and in the body of a definition.
    The common signs (∀, →, ∑, ‖) have an explanation written for foldout.
    For the others, it is the comment of the library.
    On the name of a condition, such as hu, the tooltip says what it is for.
    No tooltip on:
      a sign that has several meanings in the same entry;
      a variable, such as x;
      the Lean source section.
  - Proof, step by step: what the author does at each step, in words.
    Fixed rules, no guess: a step that no rule knows stays in Lean.
    It does not tell what is left to prove after each step.
    A blue name opens its entry.
  - Explanation at the top of the file, below the comment: the text that comes with the proof.
    It is about the whole file. Lean does not check it.
    "Read it all" unfolds it.
    Not all files have one.
  - Copy entry button, top right: choose the sections and the level of detail,
    then copy as Markdown (plain text that keeps its titles and its lists)
    and paste in a message or a note.
  - Export object button, on a definition: a file with its rules, its theorems and where it is used
  - Backbone tab: the theorems alone, the largest parts first.
      If A, then B: the theorems that link named statements, without variables.
      Bricks: the theorems that rest only on definitions and their conditions.
      Rests on: set a maximum, for the steps that need little reading.
      Without the lemmas: the theorems alone, when the author made the difference.
  - Follow the references, under a proof of one line: shows the proof of the step it names, three at most.
  - Large mark: many steps use this one. Thick link: it brings many steps of its own.
  - Select a step: all that it rests on and all that rests on it stands out, on the map too. The rest turns pale.
    Click on an empty place to see everything again.
  - Map, on the right of a large graph: click or drag on it to go there.
    Its marks: the 12 steps used the most, and the 6 theorems that gather the most steps. A click opens them.
    A theorem that only wraps a larger one is left out. The dot is the selected step.
    No map in a narrow window: widen it, or hide the lists with the ☰ button.
  - Wheel: zoom. Drag: move. Ctrl+F: search.
  - Search: three lists, the names, the comments that the authors wrote, and the texts at the top of the files.
    Tab goes from one to the next.
    The comments and the texts are in the language of the authors, most often English.
  - Change the language: list at the top right.

Content
  - foldout-viewer.exe  the program, without installation or connection.
  - samples             the nine sample proofs.
  - tools               foldout.exe, the command-line tool that makes the .db files.
  - licences            licence of foldout and of the parts it reuses.
