When using TailwindCSS and you need to set both the height and width of an element prefer using the `size-*` utility instead of separated `h-*` and `w-*` because if you need to modify both at the same time again, you'll have to update the two classes.

**Not Allowed**

```html
<div class="h-4 w-4">Hola Mundo</div>
```

**Preferred**

```html
<div class="size-4">Hola Mundo</div>
```

When using TailwindCSS and you need to add a large className don't create it in a separate constant unless is gonna be used in multiple times, I prefer you to add it directly to the className rather than putting it into a constant. Also don't create an array with the class names separated by comma just to execute a `join(" ")` at the end of the variable declaration (That's weird).

**Not Allowed**

```jsx
// Avoid, you can lose intellisense
const BASE_ICON_CLASS = [
	"size-5 inline-flex items-center",
	"rounded-md bg-dark dark:bg-white text-white dark:text-dark",
	"shadow focus:shadow-xl"
].join(" ");

export const BaseIcon = () => {
	return (
		<div className={BASE_ICON_CLASS}>Hola Mundo</div>
	)
}
```

**Preferred**

```jsx
export const BaseIcon = () => {
	return (
		<div className="size-5 inline-flex items-center rounded-md bg-dark dark:bg-white text-white dark:text-dark shadow focus:shadow-xl">Hola Mundo</div>
	)
}
```

## Idioms and KB rules

| Topic | Tailwind idiom | Applies |
| --- | --- | --- |
| `size-*` | The `size-*` utilities exist in Tailwind 3.4 and later | **Both agree** on Tailwind 3.4 or newer. On older versions keep `h-*` and `w-*` |
| Long class lists | Tailwind scans source files for complete class names. Names built from pieces (`` `text-${color}-500` ``) are not detected | **Both agree.** Write complete class names in the markup. If a long list repeats, extract a component, not a constant array joined with `join(" ")` |
