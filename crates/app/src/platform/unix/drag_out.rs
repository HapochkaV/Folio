//! Native drag sessions on macOS (AppKit) and Linux (Wayland/X11).
//! GPUI suspends the local drag and restores it when it re-enters the source window.
//! The destination performs any file operation. Never delete sources on completion.

use std::path::PathBuf;

use gpui::{App, FileDragActions, FileDragOutcome, Window};

use crate::shell::{DragOffers, DragOutEnd};

/// Starts the system's drag of `paths` out of `window`, offering what `offers` allows; how it
/// ends comes through the receiver. `None` when it couldn't start: nothing to drag, the press
/// was lost (Windows' Alt+Tab case; there is no press left to hand over), no action to offer,
/// or GPUI's platform turned it down (no pointer press to start from, the button already up).
/// UI thread, while the button is down.
pub(crate) fn start(
    paths: &[PathBuf],
    offers: DragOffers,
    after_lost_press: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<flume::Receiver<DragOutEnd>> {
    if paths.is_empty() || after_lost_press || !cx.has_active_drag() {
        return None;
    }
    let (tx, rx) = flume::bounded(1);
    let started = window.start_file_drag_out(
        paths,
        actions(offers),
        move |outcome| {
            log::debug!("drag out to another program ended: {outcome:?}");
            let _ = tx.send(end_of(outcome));
        },
        cx,
    );
    if !started {
        return None;
    }
    // The drag card is hidden while the system draws the drag outside the window. GPUI draws
    // nothing of Arke's drag while it is kept aside, and shows it again (card included) when
    // it comes back over the window: the card isn't hidden for that.
    if cx.has_global::<crate::explorer::DraggingOutside>() {
        cx.remove_global::<crate::explorer::DraggingOutside>();
        window.refresh();
    }
    Some(rx)
}

/// What the program may do with the files, from what Arke offers.
const fn actions(offers: DragOffers) -> FileDragActions {
    FileDragActions {
        copy: offers.copy,
        moves: offers.moves,
        link: offers.links,
    }
}

/// How the drag out ended, for Arke: over, whatever the program did (see the module's doc).
const fn end_of(outcome: FileDragOutcome) -> DragOutEnd {
    match outcome {
        FileDragOutcome::Copied
        | FileDragOutcome::Moved
        | FileDragOutcome::Linked
        | FileDragOutcome::Cancelled => DragOutEnd::Finished,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offers_map_to_actions() {
        let shelf = DragOffers {
            copy: true,
            moves: false,
            links: true,
        };
        assert_eq!(
            actions(shelf),
            FileDragActions {
                copy: true,
                moves: false,
                link: true,
            }
        );
    }

    #[test]
    fn every_outcome_ends_the_drag() {
        for outcome in [
            FileDragOutcome::Copied,
            FileDragOutcome::Moved,
            FileDragOutcome::Linked,
            FileDragOutcome::Cancelled,
        ] {
            assert_eq!(end_of(outcome), DragOutEnd::Finished);
        }
    }
}
