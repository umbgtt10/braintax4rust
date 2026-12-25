// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::String;
use alloc::vec::Vec;

use crate::counting::function_complexity::FunctionComplexity;
use crate::traits::module_stats::ModuleStats;
use crate::traits::overall_stats::OverallStats;

#[derive(Debug, Clone)]
pub struct BraintaxReport {
    pub version: String,
    pub target: String,
    pub overall: OverallStats,
    pub modules: Vec<ModuleStats>,
    pub functions: Vec<FunctionComplexity>,
}
