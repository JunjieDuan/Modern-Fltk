from modernfltk import (
    App,
    Flex,
    PrimaryButton,
    SecondaryButton,
    Text,
    Window,
)

app = App(theme="zinc-dark")

with Window(
    title="ModernFltk Demo",
    width=480,
    height=320,
    resizable=True,
) as window:

    with Flex.column(
        padding=24,
        gap=12,
        align="center",
    ):
        Text("ModernFltk").size(28).weight("bold")

        Text(
            "A modern Python GUI powered by Rust and FLTK."
        ).size(14).muted()

        PrimaryButton("Continue") \
            .width(140) \
            .height(40) \
            .on_click(lambda event: print("Continue"))

        SecondaryButton("Cancel") \
            .width(140) \
            .height(40) \
            .on_click(lambda event: window.close())

app.run()
