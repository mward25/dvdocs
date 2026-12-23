import { Button, Image, Loader } from '@mantine/core';
import { useEffect, useState } from 'react';
import { Link, useParams } from 'react-router';

import coffeeGif from '../resources/Coffee.gif';

function AllDoneGoHome() {
  return (
    <Button component={Link} to="/" fullWidth={true}>
      All done, click to go home
    </Button>
  );
}

export function IndexSource() {
  let params = useParams();
  let source_name = params.source;
  if (source_name === undefined) {
    console.error('Source name was undefined! This is bad!');
    return;
  }
  let [loading, setLoading] = useState<boolean>(true);
  window.dvdocAPI.onDvdocIndexSourceDone((source: string) => {
    console.log('Got index finished');
    if (source == source_name) {
      console.log('Verified index finished');
      setLoading(false);
    }
  });
  window.dvdocAPI.dvdocIndexSource(source_name);
  return (
    <>
      <h2>
        Indexing {source_name}, this may take some time.
        <br />
        Go get yourself a coffee
      </h2>
      {loading ? <Image src={coffeeGif} alt="Coffee" /> : <AllDoneGoHome />}
    </>
  );
}
