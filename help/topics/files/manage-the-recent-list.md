---
id: manage-the-recent-list
title: Manage the list of recent drawings
summary: Keep favourites, take drawings off the list, clear it, move a file to the bin, open a copy, and choose how many recent drawings show.
keywords: recent, favorites, favourites, remove, clear, delete, bin, trash, recycle bin, copy, path, number, options, menu, list
site: no
---
Each row of the list of recent drawings has a menu of its own. Right-click a row on Home or on the Open page, or press [Shift+F10](key:Shift+F10) or the Menu key on the row that has the focus.

## The row's menu {#menu}

- **Open** opens the drawing, as a click on the row does.
- **Open a copy** opens the drawing as a new drawing with no file, named "Copy of" and the file's name. Save asks where to keep it, and the file itself is only read. While this window has that very file open with unsaved changes, DiaCraft says so and opens nothing: save or undo the changes first.
- **Copy path to clipboard** puts the file's full path on the clipboard as text.
- **Add to Favorites** keeps the drawing under Favorites. On a favourite the row reads **Remove from Favorites**.
- **Remove from list** takes the drawing off Recent and Favorites. The file is not touched.
- **Clear non-favorite items** takes every drawing that is not a favourite off the list.
- **Delete file** moves the file to the bin. See [Move a file to the bin](#delete).

A row that cannot be used now is greyed, and its tip says why. What a row did is said at the bottom of the File view.

## Favorites {#favorites}

A favourite stays on the list of recent drawings while it is recent, and it is listed under **Favorites** until you remove it there. Favourites are listed by name: on Home they have a tab of their own, and on the Open page they come first, above the recent drawings. A newer drawing never pushes a favourite off. DiaCraft keeps at most 100 favourites, and it says so when you add the 101st.

## Clear the list {#clear}

**Clear non-favorite items** asks first. Choose **Clear** to take every drawing that is not a favourite off the list. Your favourites stay, and no file is deleted. This cannot be undone. **Cancel** and [Escape](key:Escape) keep the list as it is.

## Move a file to the bin {#delete}

**Delete file** asks first, and names the file and its folder. Choose **Move to Trash** (on Windows, **Move to Recycle Bin**) to move the file there. The row then goes from Recent and from Favorites. Where the bin cannot take the file, DiaCraft asks again before it deletes it permanently. [Delete a drawing file](topic:delete-a-drawing-file) says when that happens, and what the safety copies on Windows are.

## How many drawings show {#number}

On the Advanced page of [Options](cmd:window.options), under Display, **Show this number of Recent Documents** sets how many recent drawings show. It takes a whole number from 0 to 50, and starts at 50. Use **Less** and **More** to step it. A number typed above 50 keeps its first digits, as far as they go up to 50: 999 gives 9.

Home shows ten drawings at most, or fewer when the number is smaller. The Open page shows as many as the number says. At 0 no recent drawing shows, and Home says the list is turned off in Options. The list still keeps every drawing, so a larger number shows the same drawings again. Favourites show whatever the number. The number is kept with your settings ([Show this number of Recent Documents](cmd:window.recentNumber)).

> The browser version keeps no list of recent drawings, so it has no menu and no bin.
