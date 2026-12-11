# Lessons learned

Record evidence, failures and transferable discoveries.

## Horizon OpenMode_AllowAppend is not POSIX append (verified 2026-12-11)
A runtime that maps AllowAppend to "seek to end before every write" corrupts any save that is resized and rewritten at offset 0 (Unity's PlayerPrefs/save code does this). Symptom: saves grow by a full copy each time and progress is lost on reload. Fix: always write at the given offset.
