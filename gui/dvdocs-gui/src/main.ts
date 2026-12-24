import {
  app,
  BaseWindow,
  BrowserWindow,
  ipcMain,
  WebContentsView,
} from 'electron';
import { spawn, spawnSync } from 'node:child_process';
import started from 'electron-squirrel-startup';
import { DvdocSourceAddEntry } from './declarations.d';
import { promisify } from 'node:util';

declare const MAIN_WINDOW_WEBPACK_ENTRY: string;
declare const MAIN_WINDOW_PRELOAD_WEBPACK_ENTRY: string;

// Handle creating/removing shortcuts on Windows when installing/uninstalling.
if (started) {
  app.quit();
}

let docView: WebContentsView | null = null;

const createWindow = (): WebContentsView => {
  // Create the browser window.
  const mainWindow = new BaseWindow({
    height: 600,
    width: 800,
  });
  docView = new WebContentsView({
    webPreferences: {
      sandbox: true,
    },
  });
  const mainView = new WebContentsView({
    webPreferences: {
      preload: MAIN_WINDOW_PRELOAD_WEBPACK_ENTRY,
      sandbox: false,
    },
  });
  mainWindow.contentView.setLayout({
    mainAxisAlignment: 'start',
    orientation: 'horizontal',
    crossAxisAlignment: 'stretch',
    interiorMargin: { left: 0, right: 0, top: 0, bottom: 0 },
    ignoreDefaultMainAxisMargins: false,
  });
  mainView.webContents.loadURL(MAIN_WINDOW_WEBPACK_ENTRY);

  // Open the DevTools.
  // mainWindow.webContents.openDevTools();
  docView.webContents.loadURL('https://example.com/');
  mainWindow.contentView.addChildView(mainView);
  mainWindow.contentView.addChildView(docView);

  return mainView;
};

// This method will be called when Electron has finished
// initialization and is ready to create browser windows.
// Some APIs can only be used after this event occurs.
app.whenReady().then(() => {
  // On OS X it's common to re-create a window in the app when the
  // dock icon is clicked and there are no other windows open.
  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) {
      createWindow();
    }
  });
  let main = createWindow();
  ipcMain.handle('dvdoc:list', () => {
    let process = spawnSync('dvdoc', ['-s', 'list', '-j'], {
      encoding: 'utf8',
    });
    let output = process.stdout;
    return JSON.parse(output);
  });
  ipcMain.handle('dvdoc:search', (_event, query: string | undefined) => {
    console.log('Searching!');
    if (query == undefined) {
      return {};
    }
    let process = spawnSync('dvdoc', ['-s', 'search', '-j', query], {
      encoding: 'utf8',
    });
    let output = process.stdout;
    return JSON.parse(output);
  });
  ipcMain.handle(
    'dvdoc:offline-url',
    (_event, name: string | undefined, page: number | undefined) => {
      let args = ['-s', 'offline-url'];
      if (name != undefined) {
        args.push(name);
      }
      if (page != undefined) {
        if (name == undefined) {
          console.error(
            'Page was defined, but name was not. This will result in invalid behavior.',
          );
        }
        args.push(page.toString());
      }
      let process = spawnSync('dvdoc', args, {
        encoding: 'utf8',
      });
      let output = process.stdout;
      return output.trim();
    },
  );
  ipcMain.handle('dvdoc:up', () => {
    spawnSync('dvdoc', ['-s', 'up']);
  });
  ipcMain.on('dvdoc:index-source', (_entry, source: string) => {
    spawn('dvdoc', ['-s', 'index', source]).on('close', (_code) => {
      console.log(`Finished indexing ${source}!`);
      main.webContents.send('dvdoc:index-source-done', source);
    });
  });
  ipcMain.on('dvdoc:clone-source', (_entry, source: string) => {
    spawn('dvdoc', ['-s', 'clone', source]).on('close', (_code) => {
      console.log(`Finished cloning ${source}!`);
      main.webContents.send('dvdoc:clone-source-done', source);
    });
  });
  ipcMain.on('dvdoc:load', (_event, link: string) => {
    console.log('Loading: ', link);
    if (docView === null) {
      console.error('docView was null!');
    } else {
      (docView as WebContentsView).webContents.loadURL(link);
    }
  });
  ipcMain.on('dvdoc:add-source', (_event, source: DvdocSourceAddEntry) => {
    if (source.name == undefined) {
      spawnSync('dvdoc', ['-s', 'add', source.url]);
    } else {
      spawnSync('dvdoc', ['-s', 'add', '-n', source.name, source.url]);
    }
  });
});

// Quit when all windows are closed, except on macOS. There, it's common
// for applications and their menu bar to stay active until the user quits
// explicitly with Cmd + Q.
app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') {
    app.quit();
  }
});

// In this file you can include the rest of your app's specific main process
// code. You can also put them in separate files and import them here.
// import "@mantine/hooks/styles.css";
// import "@mantine/form/styles.css";
// import "@mantine/dates/styles.css";
// import "@mantine/charts/styles.css";
// import "@mantine/notifications/styles.css";
// import "@mantine/code-highlight/styles.css";
// import "@mantine/tiptap/styles.css";
// import "@mantine/dropzone/styles.css";
// import "@mantine/emoji/styles.css";
// import "@mantine/carousel/styles.css";
// import "@mantine/lightbox/styles.css";
// import "@mantine/spotlight/styles.css";
// import "@mantine/modals/styles.css";
// import "@mantine/nprogress/styles.css";
