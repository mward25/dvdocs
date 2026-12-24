//oxlint-disable eslint-plugin-unicorn/no-empty-file
// See the Electron documentation for details on how to use preload scripts:
// https://www.electronjs.org/docs/latest/tutorial/process-model#preload-scripts

import { contextBridge, ipcRenderer } from 'electron/renderer';
import { DvdocSourceAddEntry } from './declarations';

contextBridge.exposeInMainWorld('dvdocAPI', {
  dvdocList: () => ipcRenderer.invoke('dvdoc:list'),
  dvdocSearch: (query: string) => ipcRenderer.invoke('dvdoc:search', query),
  dvdocUp: () => ipcRenderer.invoke('dvdoc:up'),
  dvdocLoad: (link: string) => {
    ipcRenderer.send('dvdoc:load', link);
  },
  dvdocAddSource: (source: DvdocSourceAddEntry) => {
    ipcRenderer.send('dvdoc:add-source', source);
  },
  dvdocOfflineUrl: (name: string | undefined, page: number | undefined) =>
    ipcRenderer.invoke('dvdoc:offline-url', name, page),
  dvdocIndexSource: (source: string) => {
    ipcRenderer.send('dvdoc:index-source', source);
  },
  onDvdocIndexSourceDone: (callback: Function) =>
    ipcRenderer.on('dvdoc:index-source-done', (_event, value) =>
      callback(value),
    ),
  dvdocCloneSource: (source: string) => {
    ipcRenderer.send('dvdoc:clone-source', source);
  },
  onDvdocCloneSourceDone: (callback: Function) =>
    ipcRenderer.on('dvdoc:clone-source-done', (_event, value) =>
      callback(value),
    ),
});
