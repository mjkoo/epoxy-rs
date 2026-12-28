# epoxy-rs

Rust bindings for `libepoxy`, an OpenGL function pointer manager.

Bindings generated using a custom generator for the `gl_generator` crate.

## Why would I use this over the `gl` crate?

You probably shouldn't, `gl` does the same type of function pointer management
but requires a `get_proc_address` or similar kind of function to locate the
needed function pointers. This isn't a problem when using a library such as
`glutin` for window management, but is a problem when interacting with a Gdk
`GdkGLContext`. Using `gl` together with `epoxy` with the default generators
causes issues, as both libraries attempt to lazily resolve symbols and cache
function pointer values.

This crate is mainly useful for using OpenGL functions to draw to a `GtkGLArea`
together with the `gtk` crate. Gdk uses epoxy in the background to set up an
OpenGL context for you, but doesn't provide an easy way to locate the proper
OpenGL functions after initialization. This crate attempts to address this
issue.

## Using the bindings

Load the functions once, before the first GL call:

```rust
epoxy::load();
```

GL functions can then be called directly (`epoxy::Clear`, ...), or
`epoxy::get_proc_addr` can be passed to any crate that takes a loader function,
such as `gl`, `glow`, `glium` or `femtovg`:

```rust
gl::load_with(epoxy::get_proc_addr);
```

`epoxy::load` is only available on Unix. On other platforms, or to load
libepoxy from a specific path, open the library yourself and use
`epoxy::load_with`, for example with the `libloading` crate:

```rust
let library = unsafe { libloading::Library::new("libepoxy-0.dll") }.unwrap();
epoxy::load_with(|name| {
    unsafe { library.get::<*const c_void>(name.as_bytes()) }
        .map(|symbol| *symbol)
        .unwrap_or(ptr::null())
});
std::mem::forget(library); // the loaded functions must stay mapped
```

## Minimum supported Rust version

Rust 1.85. CI runs the tests on that version, and raising it is treated as a
breaking change.

## Can I draw to a `GtkGLArea` using `glium`?

Yes, see the
[`glium_gl_area` example](https://github.com/gtk-rs/gtk4-rs/tree/main/examples/glium_gl_area)
in `gtk4-rs`.

## Contributing

Commits on `main` must be [conventional commits](https://www.conventionalcommits.org/):
they drive the version bumps and CHANGELOG that release-please produces. Pull
requests are squash-merged, with the PR title (checked in CI) as the commit
subject. For direct commits, `lefthook install` enables a commit-msg hook that
runs the same check.
