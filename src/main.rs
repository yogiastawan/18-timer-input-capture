#![no_std]
#![no_main]

use defmt_rtt as _;
use panic_probe as _;

use cortex_m_rt::entry;
use stm32f1xx_hal::{
    flash::FlashExt,
    pac,
    prelude::*,
    rcc::{Config, RccExt},
    time::Hertz,
    timer::Timer,
};

#[entry]
fn main() -> ! {
    defmt::println!("STM32F103C8 Timer as Input Capture");

    let dp = pac::Peripherals::take().unwrap();

    let mut flash = dp.FLASH.constrain();

    let rcc = dp.RCC.constrain();

    let clock_config = Config::default()
        .use_hse(Hertz::MHz(8))
        .sysclk(Hertz::MHz(72))
        .hclk(Hertz::MHz(72))
        .pclk1(Hertz::MHz(36));

    let mut clocks = rcc.freeze(clock_config, &mut flash.acr);

    let mut gpioa = dp.GPIOA.split(&mut clocks);

    let channel_1 = gpioa.pa0.into_pull_down_input(&mut gpioa.crl);

    let timer2 = Timer::new(dp.TIM2, &mut clocks);

    let mut counter = timer2.counter_hz();

    let timer_register = unsafe { &*pac::TIM2::ptr() };

    // 00 output
    // 01 input
    // 10 Input, (Cross-mapping channel 2).
    timer_register.ccmr1_input().modify(|_, w| w.cc1s().ti1());

    timer_register
        .ccmr1_input()
        .modify(|_, w| w.ic1f().fck_int_n8());

    timer_register.ccer().modify(|_, w| w.cc1e().set_bit());

    timer_register.ccer().modify(|_, w| w.cc1p().clear_bit());

    counter.start_raw(7199, 65535);

    let mut start_press_tick = 0u16;

    let mut is_pressed = false;

    loop {
        if timer_register.sr().read().cc1if().bit_is_set() {
            let captured_tick = timer_register.ccr1().read().ccr().bits();

            let pin_is_high = channel_1.is_high();

            if pin_is_high && !is_pressed {
                start_press_tick = captured_tick;
                timer_register.ccer().modify(|_, w| w.cc1p().set_bit());

                is_pressed = true;
                defmt::println!("--- Button Pressed ---");
                defmt::println!("start: {}", start_press_tick);
            } else if !pin_is_high && is_pressed {
                let delta = captured_tick.wrapping_sub(start_press_tick);
                timer_register.ccer().modify(|_, w| w.cc1p().clear_bit());

                defmt::println!("end: {} | delta: {}", captured_tick, delta);
                defmt::println!("press long: {} ms", delta as f32 / 10f32);
                defmt::println!("----------------------");
                is_pressed = false;
            }

            timer_register.sr().modify(|_, w| w.cc1if().clear_bit());
        }
    }
}
