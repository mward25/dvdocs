import { createRoot } from 'react-dom/client';
import { HashRouter, Route, Routes } from 'react-router';
import {
  AppShell,
  Button,
  Card,
  MantineProvider,
  SimpleGrid,
  Text,
} from '@mantine/core';
import { DocList } from './components/DocList';
import { DocView } from './components/DocView';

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
      <HashRouter>
        <Routes>
          <Route path="/" element={<App />} />
          <Route path="sources">
            <Route path=":source" element={<DocView />} />
          </Route>
        </Routes>
      </HashRouter>
    </AppShell>
  </MantineProvider>,
);
