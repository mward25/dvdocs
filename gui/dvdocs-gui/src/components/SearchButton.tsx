import { Button } from '@mantine/core';
import { spotlight, Spotlight } from '@mantine/spotlight';
import { ReactNode, useEffect, useState } from 'react';
import { DvdocSearchEntry } from '../declarations';

export function DocSearchSpotLight() {
  // let actions: SpotlightActionData[] = [];
  let [query, setQuery] = useState<string>('');
  let [actionNodes, setActionNodes] = useState<ReactNode[]>();

  useEffect(() => {
    let ignore = false;
    window.dvdocAPI
      .dvdocSearch(query ?? '')
      .then((result: DvdocSearchEntry[]) => {
        if (!ignore) {
          let actions: ReactNode[] = [];
          for (let i = 0; i < result.length; i++) {
            let doc = result[i];
            actions.push(
              <Spotlight.Action
                key={doc.url}
                label={doc.title}
                onClick={() => {
                  window.dvdocAPI.dvdocLoad(doc.url);
                }}
              />,
            );
          }
          setActionNodes(actions);
        }
      });
    return () => {
      ignore = true;
    };
  }, [query, setActionNodes]);

  return (
    <>
      <Button onClick={spotlight.open} fullWidth={true}>
        Search!
      </Button>
      <Spotlight.Root query={query} onQueryChange={setQuery}>
        <Spotlight.Search placeholder="Search Through All Sources" />
        {/* I may have found the solution! Maybe try swapping out the whole ActionsList rather than just all the nodes! */}
        <Spotlight.ActionsList>
          {actionNodes ? (
            actionNodes
          ) : (
            <Spotlight.Empty>Nothing Found</Spotlight.Empty>
          )}
        </Spotlight.ActionsList>
      </Spotlight.Root>
    </>
  );
}
