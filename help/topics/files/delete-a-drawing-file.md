---
id: delete-a-drawing-file
title: Delete a drawing file
summary: Delete file on a recent drawing moves the file to the bin, warns before it deletes one the bin cannot take, and keeps safety copies on Windows.
keywords: delete, remove, bin, trash, recycle bin, permanently, safety copy, restore, get back, lost, deleted-copies, network folder, removable drive, too large, size limit, not answered, encrypted, EFS
site: no
---
Right-click a drawing on the list of recent drawings and choose **Delete file**. [Manage the list of recent drawings](topic:manage-the-recent-list) says what else a row's menu does.

## Move a file to the bin {#bin}

**Delete file** asks first, and names the file and its folder. Choose **Move to Trash** (on Windows, **Move to Recycle Bin**) to move the file there. The row then goes from Recent and from Favorites. To get the file back, restore it from the bin with your system's file manager.

When the file is no longer in its folder, or the bin refuses it, DiaCraft says why and leaves the file and its row as they are. It also refuses to delete the drawing you have open in this window.

## When the bin cannot take a file {#permanent}

On Windows, DiaCraft first checks that the drive has a Recycle Bin. It warns you when it cannot tell: for a file in a network folder or on a mapped network drive, on a drive with no Recycle Bin folder (a removable drive often has none, and a drive from which nothing was ever deleted may have none yet), on a drive that is mounted in a folder, and for a file whose full path is 260 characters or longer.

It also reads your Recycle Bin settings for the drive, and warns you when the Recycle Bin is set to remove files at once, when a policy of the computer turns it off, or when the file is larger than the size the Recycle Bin may hold.

A second question then says that the file cannot be moved to the Recycle Bin, why, and asks whether to delete it permanently. A file deleted this way cannot be got back. **Cancel** is the default, and [Escape](key:Escape) is Cancel. Only **Delete permanently** deletes the file, and only when you press it: a program that drives the window cannot say yes.

On Linux, a file is taken from its folder only after it is in a trash. If that fails, DiaCraft says why and leaves the file. On macOS, what happens to a file on a disk with no Trash, or in a network folder, has not been tried: the file may be deleted at once. Check where such a file is before you use **Delete file**.

## Safety copies on Windows {#copies}

Windows may delete a file without saying so, for example when the Recycle Bin is turned off for the drive. So before DiaCraft moves a file to the Recycle Bin on Windows, it copies the file into a folder of its own, and the status bar says where the copy is. If no copy can be made, nothing is moved. When the Recycle Bin shows the file, DiaCraft removes the copy. The safety copy of a drawing encrypted with Windows EFS is a plain copy, not encrypted.

When the Recycle Bin does not show the file, DiaCraft tells you, says where the copy is, and asks whether to delete the copy. **Keep copy** is the default.

When the Recycle Bin has not answered after a second, DiaCraft says so and says where the copy is. Windows may then be asking whether to delete the file permanently, in a question of its own that can be behind DiaCraft's window. Answer it there: no leaves the file where it is, and DiaCraft removes the copy; yes deletes the file permanently, and DiaCraft keeps the copy and asks about it. DiaCraft never answers that question for you.

The copies are in the folder `%LOCALAPPDATA%\diacraft\deleted-copies`. With portable or custom settings, `deleted-copies` is beside those settings. A copy's name begins with the time and the file's name, and the file `index.txt` there says where each copy came from.

1. To get a drawing back, copy it out of that folder and give it the name you want.
2. To remove copies you do not need, delete them there with your file manager.

DiaCraft removes a copy only when the Recycle Bin shows the file, when the file never left its folder, or when you say so. When it starts, it says in the status bar how many copies are left.
