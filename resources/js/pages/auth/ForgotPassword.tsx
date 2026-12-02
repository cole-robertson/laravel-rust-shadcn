import { Form, Head, usePage } from '@inertiajs/react';
import { CircleCheckIcon } from 'lucide-react';

import { SubmitButton, TextField } from '@/components/form-field';
import { TextLink } from '@/components/text-link';
import { Alert, AlertTitle } from '@/components/ui/alert';
import { FieldGroup } from '@/components/ui/field';
import AuthLayout from '@/layouts/AuthLayout';

export default function ForgotPassword() {
    const { status } = usePage().props;

    return (
        <AuthLayout
            title="Forgot password"
            description="Enter your email to receive a password reset link"
            footer={
                <>
                    Or, return to <TextLink href="/login">log in</TextLink>
                </>
            }
        >
            <Head title="Forgot password" />

            {status && (
                <Alert className="mb-6">
                    <CircleCheckIcon />
                    <AlertTitle>{status}</AlertTitle>
                </Alert>
            )}

            <Form action="/forgot-password" method="post">
                <FieldGroup>
                    <TextField
                        name="email"
                        type="email"
                        label="Email address"
                        placeholder="email@example.com"
                        autoComplete="email"
                        autoFocus
                        required
                    />

                    <SubmitButton>Email password reset link</SubmitButton>
                </FieldGroup>
            </Form>
        </AuthLayout>
    );
}
