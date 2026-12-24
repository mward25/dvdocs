interface DvdocEntry {
  // source: string;
  // // ...other fields as the CLI output stabilizes
  cloned: boolean;
  indexed: boolean;
  source: string;
  url: string;
}

interface DvdocSearchEntry {
  page_index: int;
  source: string;
  title: string;
  url: string;
}

interface DvdocSourceAddEntry {
  name: string | undefined;
  url: string;
}

export interface DvdocAPI {
  dvdocList: () => Promise<DvdocEntry[]>;
  dvdocUp: () => void;
  dvdocLoad: (link: string) => void;
  dvdocSearch: (query: string) => Promise<DvdocSearchEntry[]>;
  dvdocOfflineUrl: (
    name: string | undefined,
    page: number | undefined,
  ) => Promise<string>;
  dvdocAddSource: (source: DvdocSourceAddEntry) => void;
  dvdocIndexSource: (source: string) => Promise<void>;
  onDvdocIndexSourceDone: (callback: Function) => void;
  dvdocCloneSource: (source: string) => Promise<void>;
  onDvdocCloneSourceDone: (callback: Function) => void;
  // dvdocGet: (id: string) => Promise<DvdocEntry>;
  // ...
}

declare global {
  interface Window {
    dvdocAPI: DvdocAPI;
  }
}
