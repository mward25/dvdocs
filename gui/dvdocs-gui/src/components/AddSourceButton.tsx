import { Button } from '@mantine/core';
import { Link } from 'react-router';

export function AddSourceButton() {
  return (
    <Button component={Link} to="/add-source" color="green" fullWidth={true}>
      Add Source
    </Button>
  );
}
