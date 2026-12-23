import { Button, SimpleGrid, TextInput } from '@mantine/core';
import { useForm } from '@mantine/form';
import { Link, useNavigate } from 'react-router';

export default function AddSourcePage() {
  const navigate = useNavigate();
  const form = useForm({
    mode: 'uncontrolled',
    initialValues: {
      source: '',
      url: '',
    },
    validate: {
      source: (value: string) => value.length === 0,
      url: (value: string) => value.length === 0,
    },
  });
  return (
    <>
      <h2>Add New Source</h2>
      <form
        onSubmit={form.onSubmit((values: any) => {
          console.log(values);
          window.dvdocAPI.dvdocAddSource({
            name: values['source'],
            url: values['url'],
          });
          navigate('/');
        })}
      >
        <TextInput
          key={form.key('source')}
          placeholder="Source Name"
          {...form.getInputProps('source', { type: 'input' })}
        />
        <TextInput
          key={form.key('url')}
          placeholder="Source URL"
          {...form.getInputProps('url', { type: 'input' })}
        />
        <SimpleGrid mt="sm" cols={2}>
          <Button component={Link} to="/" color="red">
            Cancel
          </Button>
          <Button type="submit">Create</Button>
        </SimpleGrid>
      </form>
    </>
  );
}
