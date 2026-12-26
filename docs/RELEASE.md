# Making a release

    $env:DH2_DEER = "FOLDER"          the deer: what tools/deer-model makes, or the folder "deer" of an earlier release
    $env:DH2_ORIGINAL = "FOLDER;..."  your own original, installed or as on the CD, to compare with
    powershell -ExecutionPolicy Bypass -File tools\package.ps1

makes `dist\DeerHunterIIHD.zip`. It fails if a piece of the original, a path of this computer or a program that needs
more than Windows has got into it (`tools/package/check.py`).

Then install it like a player, into another folder, and play the silent tests in [HUNT.md](HUNT.md#testing) with it, in
both versions and also with `WGPU_BACKEND=dx12`:

    powershell -ExecutionPolicy Bypass -File "dist\Deer Hunter II HD\files\install.ps1" -Source DISC.iso -Dest FOLDER -Quiet -NoIcons

## Rules

- **Nothing of the original** goes into the repository or the download.
- **No loose sound files.** ElevenLabs allows its sounds as a part of a game, but not shared as files of their own.
  The download has them in one `sounds.dat`, and so has the public repository.
- **Credits.** The deer needs its credit, because Meshy's free plan gives it under CC BY 4.0. It is in
  `tools/package/Credits.txt`, which every copy of the mod has.

## Not tried yet

AMD and Intel graphics, laptops, Windows 10, a game controller in the hand, and a real CD in a real drive.
