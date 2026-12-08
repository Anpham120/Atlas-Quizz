import { cva, type VariantProps } from 'class-variance-authority';
import { type ComponentProps } from 'react';
import { twMerge } from 'tailwind-merge';

export const buttonVariants = cva(
    'inline-flex min-h-11 items-center justify-center gap-2 rounded-lg border-2 border-atlas-ink px-4 py-2.5 text-sm font-semibold transition-[background-color,box-shadow,transform] duration-150 focus-visible:outline-2 focus-visible:outline-offset-4 disabled:cursor-not-allowed disabled:opacity-60',
    {
        variants: {
            variant: {
                primary:
                    'bg-atlas-primary shadow-atlas hover:bg-atlas-primary-hover active:translate-y-0.5 active:shadow-none',
                outline: 'bg-white hover:bg-atlas-bg',
            },
        },
        defaultVariants: { variant: 'primary' },
    },
);

type ButtonProps = ComponentProps<'button'> & VariantProps<typeof buttonVariants>;

export function Button({ className, variant, type = 'button', ...props }: ButtonProps) {
    return <button type={type} className={twMerge(buttonVariants({ variant }), className)} {...props} />;
}
