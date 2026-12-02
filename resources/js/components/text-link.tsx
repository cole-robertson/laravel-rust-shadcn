import { Link } from '@inertiajs/react';
import type { ComponentProps } from 'react';

import { cn } from '@/lib/utils';

export function TextLink({ className, ...props }: ComponentProps<typeof Link>) {
    return (
        <Link
            className={cn(
                'font-medium text-foreground underline underline-offset-4 decoration-foreground/20 hover:decoration-current',
                className,
            )}
            {...props}
        />
    );
}
