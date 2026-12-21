import { useEffect, useState } from 'react';
import { DvdocEntry } from '../declarations';

export function getSourcesList() {
  const [sources, setSources] = useState<DvdocEntry[]>([]);
  useEffect(() => {
    let ignore = false;
    window.dvdocAPI.dvdocList().then((result) => {
      if (!ignore) {
        setSources(
          // Sort by source name
          result.toSorted((a, b) => {
            if (a.source < b.source) {
              return -1;
            } else if (a.source > b.source) {
              return 1;
            } else {
              return 0;
            }
          }),
        );
      }
    });
    return () => {
      ignore = true;
    };
  }, [setSources]);
  return sources;
}
