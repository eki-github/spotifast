Spotifast Lyrics Plus is now **Spotifast Tweaks**, and Windows gets a setup program. An unofficial fork of Spotifast, based on 0.19.0.

## New

- **A setup program for Windows.** It needs no administrator rights, adds Spotifast Tweaks to the Start menu, and removes it again from **Settings → Apps**. It can add a desktop shortcut.
- **It lives beside an original Spotifast.** Spotifast Tweaks has its own folder, settings and startup entry. The first start copies the original's settings and sign-in, and the original stays as it is.
- **A new name** in the window title, the tray, the sign-in screen and Task Manager.

If you set the earlier version to start with your computer, turn that off there first, then on again in this one.

## Install

**Windows x64:** run `spotifast-tweaks-x86_64-pc-windows-msvc-setup.exe`. Coming from the `.zip`, choose the folder you unpacked it to, and your settings stay. The `.zip` is still here for use without installing. Neither is signed, so SmartScreen may warn: choose **More info → Run anyway**.

**Linux x64 (glibc 2.39 or newer):** extract the `.tar.gz` and run `install-linux.sh`. It replaces the version under the old name.

The first start needs a Client ID from Spotify, which takes about two minutes, and Spotify Premium. The [README](https://github.com/eki-github/spotifast#install) has the steps. The automated tests install, update and remove it on Windows, but nobody has tried this version by hand there yet.

Not affiliated with Spotify, Spotifast or Spicetify.
