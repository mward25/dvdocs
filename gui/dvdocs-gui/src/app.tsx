import { createRoot } from 'react-dom/client';
import { HashRouter, Route, Routes } from 'react-router';
import { AppShell, MantineProvider } from '@mantine/core';

import { DocList } from './components/DocList';
import { DocSearchSpotLight } from './components/SearchButton';
import { AddSourceButton } from './components/AddSourceButton';
import AddSourcePage from './pages/AddSource';
import { IndexSource } from './pages/IndexSource';

function App() {
  return (
    <div>
      <DocSearchSpotLight />
      <AddSourceButton />
      <h2>Sources</h2>
      <DocList />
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
            <Route path=":source" element={<IndexSource />} />
          </Route>
        </Routes>
      </HashRouter>
    </AppShell>
  </MantineProvider>,
);
