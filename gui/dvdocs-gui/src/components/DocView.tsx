import { Button, Text } from '@mantine/core';
import { DvdocEntry } from '../declarations';
import { Link, useParams } from 'react-router';
import { useEffect, useState } from 'react';
import { getSourcesList } from '../util/sources';

export function DocView() {
  const { source } = useParams<{ source: string }>();
  window.dvdocAPI.dvdocUp();

  const [sourceInstance, setSourceInstance] = useState<DvdocEntry>();
  useEffect(() => {
    let ignore = false;
    window.dvdocAPI.dvdocList().then((result) => {
      if (!ignore) {
        let sourceInstance = result.find((elem) => elem.source == source);
        if (sourceInstance === undefined) {
          console.error("Error, didn't find source.");
          setSourceInstance(undefined);
        } else {
          setSourceInstance(sourceInstance);
        }
      }
    });
    return () => {
      ignore = true;
    };
  }, [setSourceInstance]);

  return (
    <div>
      <Button component={Link} to="/">
        Go Home
      </Button>
      <h2>Source: {source}</h2>
      {sourceInstance ? (
        <Button
          onClick={() => {
            window.dvdocAPI.dvdocLoad(sourceInstance.url);
          }}
        >
          Open
        </Button>
      ) : (
        <p>Loading...</p>
      )}
    </div>
  );
}
