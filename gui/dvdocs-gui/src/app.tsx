import { useEffect, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { DvdocEntry } from './declarations';
import {
  AppShell,
  Button,
  Card,
  MantineProvider,
  SimpleGrid,
  Text,
} from '@mantine/core';

export function DocCard({ doc }: { doc: DvdocEntry }) {
  return (
    <div>
      <Card withBorder bg="gray" radius="md">
        <Text size="lg" ta="center">
          {doc.source}
        </Text>
        <Button>Open Source</Button>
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
function App() {
  return (
    <div>
      <h2>Hello from React!</h2>
      <p>Here's some data from dvdocs:</p>
      <h2>Sources</h2>
      <DocList />
    </div>
  );
}
const root = createRoot(document.body);
root.render(
  <MantineProvider defaultColorScheme="dark">
    <AppShell>
      <App />
    </AppShell>
  </MantineProvider>,
);
