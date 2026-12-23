import { Button, Image } from '@mantine/core';
import { useState } from 'react';
import { Link, useParams } from 'react-router';

import coffeeGif from '../resources/Coffee.gif';

function AllDoneGoHome() {
  return (
    <Button component={Link} to="/" fullWidth={true}>
      All done, click to go home
    </Button>
  );
}

export function CloneSource() {
  let params = useParams();
  let source_name = params.source;
  if (source_name === undefined) {
    console.error('Source name was undefined! This is bad!');
    return;
  }
  let [loading, setLoading] = useState<boolean>(true);
  window.dvdocAPI.onDvdocCloneSourceDone((source: string) => {
    console.log('Got clone finished');
    if (source == source_name) {
      console.log('Verified clone finished');
      setLoading(false);
    }
  });
  window.dvdocAPI.dvdocCloneSource(source_name);
  return (
    <>
      <h2>
        Cloning {source_name}, this may take some time.
        <br />
        Go get yourself a coffee
      </h2>
      {loading ? <Image src={coffeeGif} alt="Coffee" /> : <AllDoneGoHome />}
    </>
  );
}
