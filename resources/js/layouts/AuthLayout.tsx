import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Toaster } from '@/components/ui/sonner';

interface Props {
    title: string;
    description: string;
    footer?: ReactNode;
    children: ReactNode;
}

export default function AuthLayout({ title, description, footer, children }: Props) {
    const { name } = usePage().props;

    return (
        <div className="flex min-h-dvh flex-col items-center justify-center gap-6 p-6">
            <Link href="/" className="flex items-center gap-2 text-sm font-medium">
                <span className="flex size-6 items-center justify-center rounded-md bg-primary text-primary-foreground">
                    {name.charAt(0)}
                </span>
                {name}
            </Link>

            <main className="flex w-full max-w-sm flex-col gap-6">
                <Card>
                    <CardHeader className="text-center">
                        <CardTitle>
                            <h1 className="text-xl">{title}</h1>
                        </CardTitle>
                        <CardDescription>{description}</CardDescription>
                    </CardHeader>
                    <CardContent>{children}</CardContent>
                </Card>

                {footer && <p className="text-center text-sm text-muted-foreground">{footer}</p>}
            </main>
            <Toaster />
        </div>
    );
}
