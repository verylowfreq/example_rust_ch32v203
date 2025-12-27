#![no_main]
#![no_std]

use core::f32::MANTISSA_DIGITS;

use panic_halt as _;

core::arch::global_asm!(include_str!("startup.S"));


fn system_init() {
    /*
    FLASH->KEYR = 0x45670123; // FLASH_Unlock_Fast();
    FLASH->KEYR = 0xCDEF89AB;

    FLASH->CTLR |= (1 << 24); // Enhanced Read Mode

    FLASH->CTLR |= (1 << 15); // FLASH_Lock_Fast();


    RCC->CTLR |= (uint32_t)0x00000001;
    RCC->CFGR0 &= (uint32_t)0xF8FF0000;
    RCC->CTLR &= (uint32_t)0xFEF6FFFF;
    RCC->CTLR &= (uint32_t)0xFFFBFFFF;
    RCC->CFGR0 &= (uint32_t)0xFF80FFFF;
    RCC->INTR = 0x009F0000;

    EXTEN->EXTEN_CTR |= EXTEN_PLL_HSI_PRE;

    /* HCLK = SYSCLK */
    RCC->CFGR0 |= (uint32_t)RCC_HPRE_DIV1;
    /* PCLK2 = HCLK */
    RCC->CFGR0 |= (uint32_t)RCC_PPRE2_DIV1;
    /* PCLK1 = HCLK */
    RCC->CFGR0 |= (uint32_t)RCC_PPRE1_DIV2;

    /*  PLL configuration: PLLCLK = HSI * 18 = 144 MHz */
    RCC->CFGR0 &= (uint32_t)((uint32_t)~(RCC_PLLSRC | RCC_PLLXTPRE | RCC_PLLMULL));

        RCC->CFGR0 |= (uint32_t)(RCC_PLLSRC_HSI_Div2 | RCC_PLLMULL18);

    /* Enable PLL */
    RCC->CTLR |= RCC_PLLON;
    /* Wait till PLL is ready */
    while((RCC->CTLR & RCC_PLLRDY) == 0)
    {
    }
    /* Select PLL as system clock source */
    RCC->CFGR0 &= (uint32_t)((uint32_t)~(RCC_SW));
    RCC->CFGR0 |= (uint32_t)RCC_SW_PLL;
    /* Wait till PLL is used as system clock source */
    while ((RCC->CFGR0 & (uint32_t)RCC_SWS) != (uint32_t)0x08)
    {
    }
  */
    // TODO: replace these dummy addresses and bitmasks with real values.
    const FLASH_KEYR: *mut u32 = 0x4002_2004 as *mut u32;
    const FLASH_CTLR: *mut u32 = 0x4002_2010 as *mut u32;

    const RCC_CTLR: *mut u32 = 0x4002_1000 as *mut u32;
    const RCC_CFGR0: *mut u32 = 0x4002_1004 as *mut u32;
    const RCC_INTR: *mut u32 = 0x4002_1008 as *mut u32;

    const EXTEN_CTR: *mut u32 = 0x4002_3800 as *mut u32;

    // EnhanceRead Mode
    const FLASH_CTLR_EHMOD: u32 = 1 << 24;
    // EnhanceRead Mode Reset bit
    const FLASH_CTLR_RSEN_ACT: u32 = 1 << 22;
    // Fast programming lock
    const FLASH_CTLR_FLOCK: u32 = 1 << 15;
    // HSI clock input mode for PLL
    const EXTEN_PLL_HSI_PRE: u32 = 1 << 4;

    const RCC_CTLR_PLLON: u32 = 1 << 24;
    const RCC_HSI_ON: u32 = 0x0000_0001;
    const RCC_HPRE_DIV1: u32 = 0x0000_0000;
    const RCC_PPRE2_DIV1: u32 = 0x0000_0000;
    const RCC_PPRE1_DIV2: u32 = 0x0000_0400;
    const RCC_PPRE1_DIV1: u32 = 0x0000_0000;
    const RCC_PLLSRC: u32 = 1 << 16;
    const RCC_PLLXTPRE: u32 = 1 << 17;
    const RCC_PLLMULL: u32 = 0x003C_0000;
    const RCC_PLLSRC_HSI_DIV2: u32 = 0x0000_0000;
    const RCC_PLLMULL18: u32 = 0x003C_0000;
    const RCC_PLLON: u32 = 0x0100_0000;
    const RCC_PLLRDY: u32 = 0x0200_0000;
    const RCC_SW: u32 = 0x0000_0003;
    const RCC_SW_PLL: u32 = 0x0000_0002;
    const RCC_SWS: u32 = 0x0000000C;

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


        // Enable HSI (High speed Internal oscilator)
        modify_u32(RCC_CTLR, |v| v | RCC_HSI_ON);

        // // Disable Clock output (MCO)
        modify_u32(RCC_CFGR0, |v| v & 0xF0FF_FFFF);

        // Disable PLL
        modify_u32(RCC_CTLR, |mut v| {
            v & !RCC_CTLR_PLLON
            // v &= 0xFEF6_FFFF;
            // v &= 0xFFFB_FFFF;
            // v
        });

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

        modify_u32(RCC_CTLR, |v| v | RCC_PLLON);

        while (read_u32(RCC_CTLR) & RCC_PLLRDY) == 0 {}

        modify_u32(RCC_CFGR0, |mut v| {
            v &= !RCC_SW;
            v |= RCC_SW_PLL;
            v
        });

        while (read_u32(RCC_CFGR0) & RCC_SWS) != 0x08 {}
    }
}

#[inline(always)]
unsafe fn read_u32(addr: *const u32) -> u32 {
    unsafe {
        core::ptr::read_volatile(addr)
    }
}

#[inline(always)]
unsafe fn write_u32(addr: *mut u32, value: u32) {
    unsafe {
        core::ptr::write_volatile(addr, value);
    }
}

#[inline(always)]
unsafe fn read_u64(addr: *const u64) -> u64 {
    unsafe {
        core::ptr::read_volatile(addr)
    }
}

#[inline(always)]
unsafe fn write_u64(addr: *mut u64, value: u64) {
    unsafe {
        core::ptr::write_volatile(addr, value);
    }
}

#[inline(always)]
unsafe fn modify_u32<F>(addr: *mut u32, f: F)
where
    F: FnOnce(u32) -> u32,
{
    unsafe {
        let v = read_u32(addr as *const u32);
        write_u32(addr, f(v));
    }
}

#[inline(always)]
unsafe fn modify_u64<F>(addr: *mut u64, f: F)
where
    F: FnOnce(u64) -> u64,
{
    unsafe {
        let v = read_u64(addr as *const u64);
        write_u64(addr, f(v));
    }
}

const RCC_APB2PCENR: *mut u32 = 0x4002_1018 as *mut u32;
const RCC_IOPAEN: u32 = 1 << 2;

const GPIOA_CFGR: *mut u64 = 0x4001_0800 as *mut u64;
const GPIOA_OUTDR: *mut u32 = 0x4001_080C  as *mut u32;


const SYSTICK_CTLR: *mut u32 =  0xE000_F000 as *mut u32;
const SYSTICK_SR: *mut u32 =    0xE000_F004 as *mut u32;
const SYSTICK_CNTL: *mut u32 =  0xE000_F008 as *mut u32;
const SYSTICK_CNTH: *mut u32 =  0xE000_F00C as *mut u32;
const SYSTICK_CNT: *mut u64 =   SYSTICK_CNTL as *mut u64;
const SYSTICK_CMPLR: *mut u32 = 0xE000_F010 as *mut u32;
const SYSTICK_CMPHR: *mut u32 = 0xE000_F014 as *mut u32;
const SYSTICK_CMPR: *mut u64 = SYSTICK_CMPLR as *mut u64;

// Initialize counter value
const SYSTICK_INIT: u32 = 1 << 5;
// Mode (0: Upcount, 1: Downcount)
const SYSTICK_MODE: u32 = 1 << 4;
// Counter auto reload
const SYSTICK_STRE: u32 = 1 << 3;
// Clock source selector
const SYSTICK_STCTL: u32 = 1 << 2;
// SysTick Enabled
const SYSTICK_STE: u32 = 1 << 0;

fn systick_init() {
    unsafe {
        // let cmp_value: u64 = 144_000 - 1;
        // write_u32(SYSTICK_CMPLR, (cmp_value & 0xffffffff) as u32);
        // write_u32(SYSTICK_CMPHR, (cmp_value >> 32) as u32);
        // modify_u32(SYSTICK_CTLR, |mut v| {
        //     v |= SYSTICK_STRE;
        //     v |= SYSTICK_STCTL;
        //     // v |= SYSTICK_STE;
        //     v
        // });
    }
}

fn systick_delay(delay_ms: u32) {
    // let counter:u64 = (delay_ms * 8_000_000) as u64;
    // let counter = 144_000_000 as u64;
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

const USART1_STATR: *mut u32 = 0x4001_3800 as *mut u32;
const USART1_DATAR: *mut u32 = 0x4001_3804 as *mut u32;
const USART1_BRR: *mut u32 =   0x4001_3808 as *mut u32;
const USART1_CTLR1: *mut u32 = 0x4001_380C as *mut u32;
const USART1_CTLR2: *mut u32 = 0x4001_3810 as *mut u32;
const USART1_CTLR3: *mut u32 = 0x4001_3814 as *mut u32;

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

#[unsafe(no_mangle)]
extern "C"
fn main() -> ! {
    system_init();

    uart_init();

    // systick_init();


    unsafe {
        modify_u32(RCC_APB2PCENR, |mut v| {
            v |= RCC_IOPAEN;
            v
        });
        // Clear PA5 config (4 bits), then set to output push-pull, 50MHz.
        modify_u64(GPIOA_CFGR, |v| v & !(0xF << (5 * 4)));
        modify_u64(GPIOA_CFGR, |v| v | 0b0011 << (5 * 4));
    }

    uart_write_str("Hello, world!");

    loop {
        unsafe {
            modify_u32(GPIOA_OUTDR, |v| v | (1 << 5));

            systick_delay(100);

            modify_u32(GPIOA_OUTDR, |v| v & !(1 << 5));
            systick_delay(1000);
            
            uart_write_str("!");
        }
    }
}
