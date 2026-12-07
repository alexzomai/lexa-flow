# mobile — iOS, Android and cross-platform apps

## Boss
- Say in the brief which platforms and minimum OS versions the change must work on; for a cross-platform app, whether both must be checked.
- Slice by screen or flow; shared navigation, theming and storage go to one slice.
- A worker has a simulator or an emulator at best. Ask it to state plainly what it ran and what nobody has seen on a real device, and tell the user what to check by hand.
- Store release, signing and review are the user's steps. A change that needs a new permission or a privacy declaration: tell the user.
- Backend changes the app depends on ship first and stay compatible with the app versions already installed.

## Worker
- Run it on a simulator or emulator if the machine has one: a small phone and a large one, portrait and, if the app allows it, landscape.
- Check safe areas (notch, home indicator, status bar), dark mode, and the largest system font size.
- The on-screen keyboard must not cover the field or the submit button.
- Walk the unhappy paths: no network, slow network, permission denied, the app sent to the background and brought back mid-flow, a cold start from a deep link or a notification.
- Old app versions keep talking to the same server: do not change what they depend on.
- Keep work off the main thread; a list with many items should still scroll.
- Say in the report what you could not run: a real device, the other platform, push, payments.

## Reviewer
- Run the app (emulator or device) and go through the changed screens: the main path, back, wrong input.
- Rotate, send the app to the background and return, kill the process and reopen: is the state what a user expects?
- Refuse the permission the feature asks for: there must be a working path.
- Large fonts and a long translation on the changed screens; the screen reader on new controls.
- Both platforms when the code is shared.
- If you cannot run the app, say so first in `Coverage` instead of approving the look from the diff.
