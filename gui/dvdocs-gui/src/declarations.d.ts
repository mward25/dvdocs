interface DvdocEntry {
  // source: string;
  // // ...other fields as the CLI output stabilizes
  cloned: boolean;
  indexed: boolean;
  source: string;
  url: string;
}

export interface DvdocAPI {
  dvdocList: () => Promise<DvdocEntry[]>;
  dvdocUp: () => void;
  dvdocLoad: (link: string) => void;
  // dvdocGet: (id: string) => Promise<DvdocEntry>;
  // ...
}

declare global {
  interface Window {
    dvdocAPI: DvdocAPI;
  }
}
