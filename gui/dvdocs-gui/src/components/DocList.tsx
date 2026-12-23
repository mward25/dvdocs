import { Button, Card, SimpleGrid, Text } from '@mantine/core';
import { DvdocEntry } from '../declarations';
import { useEffect, useState } from 'react';
import { Link } from 'react-router';

export function DocCard({ doc }: { doc: DvdocEntry }) {
  return (
    <div>
      <Card withBorder bg="gray" radius="md">
        <Text size="lg" ta="center">
          {doc.source}
        </Text>
        <Button
          onClick={() => {
            window.dvdocAPI.dvdocLoad(doc.url);
          }}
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

export function DocList() {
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
          ? sources.map((item) => <DocCard doc={item}></DocCard>)
          : 'Loading...'}
      </SimpleGrid>
    </div>
  );
}
