#![no_main]
#![no_std]


// パニックハンドラの定義

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_panic: &PanicInfo<'_>) -> ! {
    loop {}
}

// スタートアップコード（アセンブリ言語）

core::arch::global_asm!(include_str!("startup.s"));

// レジスタアドレスとビットフラグの定数
mod registers;
use crate::registers::*;


fn flash_enable_enhance_read_mode() {
    unsafe {
        // Unlock flash-related operations
        write_u32(FLASH_KEYR, 0x4567_0123);
        write_u32(FLASH_KEYR, 0xCDEF_89AB);

        // Enable EnahcenRead Mode
        modify_u32(FLASH_CTLR, |mut v| {
            v |= FLASH_CTLR_EHMOD;
            v
        });

        // Lock FastProgramming operations
        modify_u32(FLASH_CTLR, |mut v| {
            v |= FLASH_CTLR_FLOCK;
            v
        });
    }
}


fn clock_init_hsi_144mhz() {
    unsafe {
        // Enable HSI (High speed Internal oscilator)
        modify_u32(RCC_CTLR, |v| v | RCC_HSI_ON);

        // // Disable Clock output (MCO)
        modify_u32(RCC_CFGR0, |v| v & 0xF0FF_FFFF);

        // Disable PLL
        modify_u32(RCC_CTLR, |v| v & !RCC_CTLR_PLLON);

        // Set USB Prescalor and PLL mul factor
        // modify_u32(RCC_CFGR0, |v| v & 0xFF00_FFFF);
        modify_u32(RCC_CFGR0, |mut v| {
            v &= !(0x3 << 22);
            v |= 0x2 << 22;
            v
        });

        // Clear interrupt flags
        write_u32(RCC_INTR, 0x00FF_0000);

        // Select HSI/1 as PLL input
        modify_u32(EXTEN_CTR, |v| v | EXTEN_PLL_HSI_PRE);

        // AHB clock source is SYSCLK / 1.
        // APB1 clock source is HCLK / 1.
        // APB2 clock source is HCLK / 1.
        // modify_u32(RCC_CFGR0, |v| v | RCC_HPRE_DIV1 | RCC_PPRE2_DIV1 | RCC_PPRE1_DIV2);
        modify_u32(RCC_CFGR0, |v| v | RCC_HPRE_DIV1 | RCC_PPRE2_DIV1 | RCC_PPRE1_DIV1);


        modify_u32(RCC_CFGR0, |mut v| {
            v &= !(RCC_PLLSRC | RCC_PLLXTPRE | RCC_PLLMULL);
            v |= RCC_PLLSRC_HSI_DIV2 | RCC_PLLMULL18;
            v
        });

        // Enable PLL
        modify_u32(RCC_CTLR, |v| v | RCC_PLLON);

        // Wait until PLL ready
        while (read_u32(RCC_CTLR) & RCC_PLLRDY) == 0 {}

        // Set PLL as System clock source
        modify_u32(RCC_CFGR0, |mut v| {
            v &= !RCC_SW;
            v |= RCC_SW_PLL;
            v
        });

        // Wait until clock changed
        while (read_u32(RCC_CFGR0) & RCC_SWS) != 0x08 {}
    }
}


fn systick_delay(delay_ms: u32) {
    let counter = (delay_ms * (144_000_000 / 1000)) as u64;
    
    unsafe {
        // フラグをクリア（0書き込み）
        write_u32(SYSTICK_SR, 0);

        // レジスタを初期化
        write_u32(SYSTICK_CTLR, 0);

        // 初期値を書き込み
        write_u64(SYSTICK_CNT, counter);

        // カウンタを初期化
        // modify_u32(SYSTICK_CTLR, |v| v | SYSTICK_INIT);
        // HCLKをクロックソースに選択
        modify_u32(SYSTICK_CTLR, |v| v | SYSTICK_STCTL);
        // ダウンカウントモードに設定
        modify_u32(SYSTICK_CTLR, |v| v | SYSTICK_MODE);

        // タイマー有効
        modify_u32(SYSTICK_CTLR, |v|v | SYSTICK_STE);

        // フラグがセットされるまで待機
        while (read_u32(SYSTICK_SR) & 0x01) != (1 << 0) {
            core::arch::asm!("nop");
        }
        
        // フラグをクリア
        write_u32(SYSTICK_SR, 0);
        // タイマーを停止
        modify_u32(SYSTICK_CTLR, |v| v & !SYSTICK_STE);
    }
}


fn uart_init() {
    unsafe {
        // Enable GPIOA clock
        modify_u32(RCC_APB2PCENR, |v| v | (1 << 2));
        // Clear PA9 config
        modify_u64(GPIOA_CFGR, |v| v & !(0b1111 << (9 * 4)));
        // Set PA9 as ALT-PP at 50MHz
        modify_u64(GPIOA_CFGR, |v | v | 0b1011 << (9 * 4));

        // Enable USART1 clock
        modify_u32(RCC_APB2PCENR, |v| v | (1 << 14));

        // Clear configs
        write_u32(USART1_CTLR1, 0);
        write_u32(USART1_CTLR2, 0);
        write_u32(USART1_CTLR3, 0);

        // Enable Transmitter
        modify_u32(USART1_CTLR1, |v| v | 1 << 3);


        // Set Baudrate Prescaler
        // modify_u32(USART1_BRR, |_| {
        //     // let system_clock = 144_000_000;
        //     // let target_baudrate = 115200;
        //     // BaudRate = FCLK/(16 * USARTDIV)
        //     // USARTDIV = DIV_M + (DIV_F / 16)

        //     /* 144_000_000 / 115200 = 1250
        //        1250 / 16 = 78.125
        //         USARTDIV = 78.125
        //         DIV_M = 78
        //         DIV_F = 2
        //      */
        //     let mantissa = 78;
        //     let fraction = 2;
        //     let mut v: u32 = 0;
        //     v |= (mantissa & 0xfff) << 4;
        //     v |= fraction & 0xf;
        //     v
        // });

        modify_u32(USART1_BRR, |_| {

        /* ボーレート設定
           USARTDIV = PCLK2 / baudrate
           BRR = mantissa<<4 | fraction
        */
        // uint32_t pclk2 = 72000000;  // APB2 クロック
        // uint32_t usartdiv = (pclk2 + (baudrate / 2U)) / baudrate;
        // USART1->BRR = usartdiv;

            let base_clock: u32 = 144_000_000;
            let baudrate: u32 = 115_200;
            let usartdiv: u32 = (base_clock + (baudrate / 2)) / baudrate;
            usartdiv
        });

        // Enable USART1
        modify_u32(USART1_CTLR1, |v| v | 1 << 13);
    }

}


fn uart_write_u8(data:u8) {
    unsafe {
        while (read_u32(USART1_STATR) & (1 << 6)) == 0 {}
        // modify_u32(USART1_STATR, |v| v & !(1 << 6));
        write_u32(USART1_DATAR, data as u32);
    }
}

fn uart_write_str(s:&str) {
    for b in s.as_bytes() {
        uart_write_u8(*b);
    }
}

fn led_init() {
    unsafe {
        // GPIOAにクロックを供給し、モジュールを有効化
        modify_u32(RCC_APB2PCENR, |v| v | RCC_IOPAEN);

        // Clear PA5 config (4 bits), then set to output push-pull, 50MHz.
        modify_u64(GPIOA_CFGR, |v| v & !(0xF << (5 * 4)));
        modify_u64(GPIOA_CFGR, |v| v | 0b0011 << (5 * 4));
    }
}

fn led_set(enabled: bool) {
    unsafe {
        if enabled {
            modify_u32(GPIOA_OUTDR, |v| v | (1 << 5));
        } else {
            modify_u32(GPIOA_OUTDR, |v| v & !(1 << 5));
        }
    }
}

#[unsafe(no_mangle)]
extern "C"
fn main() -> ! {
    flash_enable_enhance_read_mode();
    clock_init_hsi_144mhz();

    uart_init();
    led_init();

    uart_write_str("Hello, world!");

    loop {
        led_set(true);

        systick_delay(100);

        led_set(false);
        systick_delay(1000);

        uart_write_str("!");
    }
}
