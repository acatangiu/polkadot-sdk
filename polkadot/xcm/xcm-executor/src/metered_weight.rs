// Copyright (C) Parity Technologies (UK) Ltd.
// This file is part of Polkadot.

// Polkadot is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

// Polkadot is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License
// along with Polkadot.  If not, see <http://www.gnu.org/licenses/>.

//! Weight that is metered while an instruction executes, instead of being weighed up front.
//!
//! The weight of most XCM work is known from the message alone, and
//! [`WeightBounds::weight`](crate::traits::WeightBounds::weight) charges for it before execution.
//! Some work cannot be weighed that way: an asset transactor that calls a smart contract runs
//! code whose cost is only known once it has run.
//!
//! For such work the executor gives the instructions that move assets a budget of metered
//! weight. Code that the executor calls, such as a
//! [`TransactAsset`](crate::traits::TransactAsset) implementation, asks for the budget with
//! [`remaining`], must not use more than that, and reports what it used with [`consume`].
//!
//! The budget is bounded by
//! [`WeightBounds::metered_weight_reserve`](crate::traits::WeightBounds::metered_weight_reserve)
//! and, for a message that pays with `PayFees`, by what its fees register can pay for. Outside
//! of an instruction that the executor gives a budget to, the budget is zero.

use sp_weights::WeightMeter;
use xcm::latest::Weight;

environmental::environmental!(budget: WeightMeter);

/// Runs `f` with `meter` as the budget of metered weight.
pub(crate) fn using<R>(meter: &mut WeightMeter, f: impl FnOnce() -> R) -> R {
	budget::using(meter, f)
}

/// The metered weight that the running instruction may still use.
pub fn remaining() -> Weight {
	budget::with(|meter| meter.remaining()).unwrap_or_default()
}

/// Records `weight` as used by the running instruction, at most what is [`remaining`].
pub fn consume(weight: Weight) {
	budget::with(|meter| {
		let weight = weight.min(meter.remaining());
		meter.consume(weight);
	});
}
