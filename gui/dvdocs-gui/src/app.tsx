import { createRoot } from 'react-dom/client';
import { HashRouter, Route, Routes } from 'react-router';
import { AppShell, Group, MantineProvider, Switch } from '@mantine/core';

import { DocList } from './components/DocList';
import { DocSearchSpotLight } from './components/SearchButton';
import { AddSourceButton } from './components/AddSourceButton';
import AddSourcePage from './pages/AddSource';
import { IndexSource } from './pages/IndexSource';
import { useState } from 'react';
import { CloneSource } from './pages/CloneSource';

function App() {
  let [online, setOnline] = useState(true);
  return (
    <div>
      <DocSearchSpotLight />
      <Group justify="space-between">
        <AddSourceButton />
        <Switch
          checked={online}
          onChange={(e) => {
            setOnline(e.currentTarget.checked);
          }}
          size="xl"
          onLabel="Online"
          offLabel="Offline"
        />
      </Group>
      <h2>Sources</h2>
      <DocList online={online} />
    </div>
  );
}

const root = createRoot(document.body);
root.render(
  <MantineProvider defaultColorScheme="dark">
    <AppShell>
      <HashRouter>
        <Routes>
          <Route path="/" element={<App />} />
          <Route path="add-source" element={<AddSourcePage />} />
          <Route path="index">
            <Route path=":source" element={<IndexSource />} />
          </Route>
          <Route path="clone">
            <Route path=":source" element={<CloneSource />} />
          </Route>
        </Routes>
      </HashRouter>
    </AppShell>
  </MantineProvider>,
);
