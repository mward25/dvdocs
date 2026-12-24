import { Button, Card, SimpleGrid, Text, Tooltip } from '@mantine/core';
import { DvdocEntry } from '../declarations';
import { useEffect, useState } from 'react';
import { Link } from 'react-router';

export function DocCard({ doc, online }: { doc: DvdocEntry; online: boolean }) {
  let [offlineUrl, setOfflineUrl] = useState<string>();
  useEffect(() => {
    let ignore = false;
    window.dvdocAPI.dvdocOfflineUrl(doc.source, undefined).then((result) => {
      if (!ignore) {
        setOfflineUrl(result);
      }
    });
    return () => {
      ignore = true;
    };
  }, [setOfflineUrl]);
  let can_display =
    (doc.cloned == true && offlineUrl != undefined) || online == true;
  return (
    <div>
      <Card withBorder bg="gray" radius="md">
        <Text size="lg" ta="center">
          {doc.source}
        </Text>
        <Button
          onClick={() => {
            if (online) {
              window.dvdocAPI.dvdocLoad(doc.url);
            } else {
              // I can do cast here because we defined the button as disabled when offlineUrl is undefined, so I know if the user clicks the button that offlineUrl is not undefined.
              window.dvdocAPI.dvdocLoad(offlineUrl as string);
            }
          }}
          disabled={!can_display}
        >
          Open
        </Button>
        <Button component={Link} to={'/clone/' + doc.source} color="grape">
          Clone
        </Button>
        <Button component={Link} to={'/index/' + doc.source} color="violet">
          Index
        </Button>
      </Card>
    </div>
  );
}

export function DocList({ online }: { online: boolean }) {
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
  return (
    <div>
      <SimpleGrid cols={3}>
        {sources
          ? sources.map((item) => (
              <DocCard online={online} doc={item}></DocCard>
            ))
          : 'Loading...'}
      </SimpleGrid>
    </div>
  );
}
