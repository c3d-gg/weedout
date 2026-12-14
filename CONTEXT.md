# Weedout vocabulary

## What survives closing the app?

| Action | What it keeps | Can I resume editing? |
| --- | --- | --- |
| Import privately (default) | The photo and edits in memory | Until the photo is replaced or the app exits. **Resume edit** works from Home. |
| Save to Library | An editable local project with the photo and committed edits | Yes, including after restarting without the model installed. |
| Save PNG | A full-size export with transparency or a solid background | The PNG contains rendered pixels only. |
| Copy image | A rendered image on the system clipboard | Copying leaves the project's save and export status unchanged. |

**Save imports to Library** applies to future imports. **Save to Library**
keeps the current private photo and starts autosaving its edits. Exporting
a PNG from a private session leaves the session private.

## From photo to cutout

- **Photo** is the original image after orientation, including any source
  transparency. The editor keeps it available for comparison.
- **Segmentation** is the model's initial estimate of the foreground.
  **Run again** creates a replacement that can be undone.
- **Mask** is the current opacity of each pixel. White keeps a pixel,
  black hides it and gray leaves it partially visible in the cutout.
- **Edge refinement** can clean up foreground colors or estimate a more
  detailed opacity map (a **matte**). The editor applies slider adjustments
  before replaying **Erase** and **Restore** strokes in source coordinates.
- **Cutout** combines the foreground colors with the mask. The editor
  displays a smaller **preview** when needed. Export uses full resolution.

## Which edits count?

A **session** holds the active photo, its editing state and any pending
work. A drag can change the preview before the gesture finishes. Only
committed edits enter the project. Each change, including undo or redo,
advances the **revision**.

A save or export captures one revision. If the user edits again before a
write finishes, the earlier completion cannot mark the newer revision
saved. Reopening a **project** starts a fresh undo history from the saved
edits. See [document sessions](crates/application/README.md).

## What ran?

A **model** supplies the weights for a task. Lite, General and Portrait
perform segmentation. Fine detail uses a separate model, ViTMatte.
The **runtime** executes the model on a **device**.

**Automatic** is a preference. A run can use NVIDIA CUDA for segmentation
and the CPU for edge cleanup. **CPU fallback** means an attempted
accelerated stage ran on the CPU instead. **CPU only** skips CUDA.
