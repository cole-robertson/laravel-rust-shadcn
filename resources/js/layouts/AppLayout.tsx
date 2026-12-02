import { Link, router, usePage } from '@inertiajs/react';
import { BookOpenIcon, ChevronsUpDownIcon, CodeXmlIcon, HouseIcon, LogOutIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import {
    Sidebar,
    SidebarContent,
    SidebarFooter,
    SidebarGroup,
    SidebarGroupContent,
    SidebarHeader,
    SidebarInset,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
    SidebarProvider,
    SidebarTrigger,
    useSidebar,
} from '@/components/ui/sidebar';
import { Button } from '@/components/ui/button';
import { TooltipProvider } from '@/components/ui/tooltip';
import type { User } from '@/types/inertia';

const mainNav = [{ title: 'Dashboard', href: '/dashboard', icon: HouseIcon }];

const footerNav = [
    { title: 'Repository', href: 'https://github.com/cole-robertson/laravel-rust-shadcn', icon: CodeXmlIcon },
    { title: 'Documentation', href: 'https://laravel.com/rust/docs', icon: BookOpenIcon },
];

export default function AppLayout({ children }: { children: ReactNode }) {
    const { name, auth } = usePage().props;
    const { url } = usePage();
    const user = auth.user!;

    return (
        <TooltipProvider>
            <SidebarProvider>
                <Sidebar collapsible="icon" variant="inset">
                    <SidebarHeader>
                        <SidebarMenu>
                            <SidebarMenuItem>
                                <SidebarMenuButton size="lg" asChild>
                                    <Link href="/dashboard">
                                        <span className="flex aspect-square size-8 items-center justify-center rounded-lg bg-sidebar-primary font-semibold text-sidebar-primary-foreground">
                                            {name.charAt(0)}
                                        </span>
                                        <span className="truncate font-medium">{name}</span>
                                    </Link>
                                </SidebarMenuButton>
                            </SidebarMenuItem>
                        </SidebarMenu>
                    </SidebarHeader>

                    <SidebarContent role="navigation" aria-label="Main">
                        <SidebarGroup>
                            <SidebarMenu>
                                {mainNav.map((item) => (
                                    <SidebarMenuItem key={item.href}>
                                        <SidebarMenuButton
                                            asChild
                                            isActive={url.startsWith(item.href)}
                                            tooltip={item.title}
                                        >
                                            <Link
                                                href={item.href}
                                                aria-current={url.startsWith(item.href) ? 'page' : undefined}
                                            >
                                                <item.icon />
                                                <span>{item.title}</span>
                                            </Link>
                                        </SidebarMenuButton>
                                    </SidebarMenuItem>
                                ))}
                            </SidebarMenu>
                        </SidebarGroup>

                        <SidebarGroup className="mt-auto">
                            <SidebarGroupContent>
                                <SidebarMenu>
                                    {footerNav.map((item) => (
                                        <SidebarMenuItem key={item.href}>
                                            <SidebarMenuButton asChild size="sm" tooltip={item.title}>
                                                <a href={item.href} target="_blank" rel="noreferrer">
                                                    <item.icon />
                                                    <span>{item.title}</span>
                                                </a>
                                            </SidebarMenuButton>
                                        </SidebarMenuItem>
                                    ))}
                                </SidebarMenu>
                            </SidebarGroupContent>
                        </SidebarGroup>
                    </SidebarContent>

                    <SidebarFooter>
                        <SidebarMenu>
                            <SidebarMenuItem>
                                <UserMenu user={user} />
                            </SidebarMenuItem>
                        </SidebarMenu>
                    </SidebarFooter>
                </Sidebar>

                <SidebarInset>
                    <header className="flex h-12 items-center gap-2 px-4">
                        <SidebarTrigger className="-ml-1" />
                        <MobileUserMenu user={user} />
                    </header>
                    <div className="flex flex-1 flex-col px-6 pb-6 lg:px-8">{children}</div>
                </SidebarInset>
            </SidebarProvider>
        </TooltipProvider>
    );
}

function initials(name: string) {
    return name
        .split(/\s+/)
        .map((part) => part.charAt(0))
        .slice(0, 2)
        .join('')
        .toUpperCase();
}

function UserAvatar({ user, decorative }: { user: User; decorative?: boolean }) {
    return (
        <Avatar className="rounded-lg" aria-hidden={decorative}>
            <AvatarFallback className="rounded-lg text-foreground">{initials(user.name)}</AvatarFallback>
        </Avatar>
    );
}

function UserMenuContent({ side, align }: { side: 'top' | 'bottom'; align: 'start' | 'end' }) {
    return (
        <DropdownMenuContent side={side} align={align} className="min-w-48">
            <DropdownMenuGroup>
                <DropdownMenuItem onSelect={() => router.post('/logout')}>
                    <LogOutIcon />
                    Log out
                </DropdownMenuItem>
            </DropdownMenuGroup>
        </DropdownMenuContent>
    );
}

// On phones the sidebar is a sheet, so the header carries the user menu, as in the Flux kit.
function MobileUserMenu({ user }: { user: User }) {
    if (!useSidebar().isMobile) return null;

    return (
        <DropdownMenu modal={false}>
            <DropdownMenuTrigger asChild>
                <Button variant="ghost" size="icon-lg" className="ml-auto" aria-label={`${user.name} menu`}>
                    <UserAvatar user={user} decorative />
                </Button>
            </DropdownMenuTrigger>
            <UserMenuContent side="bottom" align="end" />
        </DropdownMenu>
    );
}

function UserMenu({ user }: { user: User }) {
    return (
        // Non-modal, so the page stays in the accessibility tree while the menu is open.
        <DropdownMenu modal={false}>
            <DropdownMenuTrigger asChild>
                <SidebarMenuButton size="lg" className="data-[state=open]:bg-sidebar-accent">
                    <UserAvatar user={user} />
                    <span className="truncate font-medium">{user.name}</span>
                    <ChevronsUpDownIcon className="ml-auto" />
                </SidebarMenuButton>
            </DropdownMenuTrigger>
            <UserMenuContent side="top" align="start" />
        </DropdownMenu>
    );
}
