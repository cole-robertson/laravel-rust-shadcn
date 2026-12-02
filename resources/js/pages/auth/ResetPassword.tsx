import { Form, Head } from '@inertiajs/react';

import { PasswordField, SubmitButton, TextField } from '@/components/form-field';
import { FieldGroup } from '@/components/ui/field';
import AuthLayout from '@/layouts/AuthLayout';

interface Props {
    token: string;
    email: string;
}

export default function ResetPassword({ token, email }: Props) {
    return (
        <AuthLayout title="Reset password" description="Please enter your new password below">
            <Head title="Reset password" />

            <Form
                action="/reset-password"
                method="post"
                transform={(data) => ({ ...data, token, email })}
                resetOnError={['password', 'password_confirmation']}
            >
                <FieldGroup>
                    <TextField
                        name="email"
                        type="email"
                        label="Email address"
                        defaultValue={email}
                        autoComplete="username"
                        readOnly
                        className="bg-muted"
                    />

                    <PasswordField
                        name="password"
                        label="Password"
                        placeholder="Password"
                        autoComplete="new-password"
                        autoFocus
                        required
                    />

                    <PasswordField
                        name="password_confirmation"
                        label="Confirm password"
                        placeholder="Confirm password"
                        autoComplete="new-password"
                        required
                    />

                    <SubmitButton>Reset password</SubmitButton>
                </FieldGroup>
            </Form>
        </AuthLayout>
    );
}
