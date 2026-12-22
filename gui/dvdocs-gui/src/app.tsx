import { createRoot } from 'react-dom/client';
import { HashRouter, Route, Routes } from 'react-router';
import { AppShell, MantineProvider } from '@mantine/core';
import { DocList } from './components/DocList';
import { DocSearchSpotLight } from './components/SearchButton';

function App() {
  return (
    <div>
      <DocSearchSpotLight />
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
          {/* <Route path="sources"> */}
          {/*   <Route path=":source" element={<DocView />} /> */}
          {/* </Route> */}
        </Routes>
      </HashRouter>
    </AppShell>
  </MantineProvider>,
);
