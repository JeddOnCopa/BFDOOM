use crate::{
    io::{Device, Input},
    vm::Observer,
};
use std::{collections::BTreeMap, io, time::Instant};

pub struct FrameClock<D> {
    pub device: D,
    marker: Vec<u8>,
    prefix: Vec<usize>,
    matched: usize,
    last: Instant,
    pub nanoseconds: Vec<u128>,
}

impl<D> FrameClock<D> {
    pub fn new(device: D, marker: Vec<u8>) -> Self {
        let mut prefix = vec![0; marker.len()];
        for i in 1..marker.len() {
            let mut j = prefix[i - 1];
            while j != 0 && marker[i] != marker[j] {
                j = prefix[j - 1];
            }
            if marker[i] == marker[j] {
                j += 1;
            }
            prefix[i] = j;
        }
        Self {
            device,
            marker,
            prefix,
            matched: 0,
            last: Instant::now(),
            nanoseconds: Vec::new(),
        }
    }
}

impl<D: Device> Device for FrameClock<D> {
    fn input(&mut self) -> io::Result<Input> {
        self.device.input()
    }
    fn output(&mut self, byte: u8) -> io::Result<()> {
        self.device.output(byte)?;
        if self.marker.is_empty() {
            return Ok(());
        }
        while self.matched > 0 && byte != self.marker[self.matched] {
            self.matched = self.prefix[self.matched - 1];
        }
        if byte == self.marker[self.matched] {
            self.matched += 1;
        }
        if self.matched == self.marker.len() {
            let now = Instant::now();
            self.nanoseconds.push((now - self.last).as_nanos());
            self.last = now;
            self.matched = self.prefix[self.matched - 1];
        }
        Ok(())
    }
}

pub struct Region {
    pub start: usize,
    pub end: usize,
    pub label: String,
}

#[derive(Default)]
pub struct Sample {
    pub dispatches: u64,
    pub source_steps: u64,
    pub pointer_steps: u64,
    pub entries: u64,
    pub nanoseconds: u128,
    pub touched: Vec<bool>,
}

pub struct Profiler {
    pub regions: Vec<Region>,
    pub by_label: BTreeMap<String, Sample>,
    calls: BTreeMap<usize, Vec<String>>,
}

impl Profiler {
    pub fn parse(text: &str) -> Result<Self, &'static str> {
        let mut regions: Vec<Region> = Vec::new();
        let mut calls: BTreeMap<usize, Vec<String>> = BTreeMap::new();
        for line in text.lines().filter(|line| !line.trim().is_empty()) {
            if let Some(entry) = line.strip_prefix('@') {
                let (offset, label) = entry.split_once(' ').ok_or("invalid call entry")?;
                let offset = offset.parse().map_err(|_| "invalid call offset")?;
                calls.entry(offset).or_default().push(label.to_owned());
                continue;
            }
            let mut parts = line.splitn(3, ' ');
            let start: usize = parts
                .next()
                .and_then(|n| n.parse().ok())
                .ok_or("invalid profile start")?;
            let end = parts
                .next()
                .and_then(|n| n.parse().ok())
                .ok_or("invalid profile end")?;
            let label = parts
                .next()
                .filter(|s| !s.is_empty())
                .ok_or("missing profile label")?;
            if start >= end || regions.last().is_some_and(|item| item.end > start) {
                return Err("profile regions must be sorted and disjoint");
            }
            regions.push(Region {
                start,
                end,
                label: label.to_owned(),
            });
        }
        Ok(Self {
            regions,
            by_label: BTreeMap::new(),
            calls,
        })
    }

    pub fn boundaries(&self) -> Vec<usize> {
        let mut boundaries: Vec<_> = self
            .regions
            .iter()
            .flat_map(|region| [region.start, region.end])
            .chain(self.calls.keys().copied())
            .collect();
        boundaries.sort_unstable();
        boundaries.dedup();
        boundaries
    }
}

impl Observer for Profiler {
    type Stamp = (Instant, usize);
    fn begin(&mut self, offset: usize) -> Self::Stamp {
        (Instant::now(), offset)
    }
    fn end(
        &mut self,
        (start, offset): Self::Stamp,
        source_steps: u64,
        pointer_steps: u64,
        low: usize,
        high: usize,
    ) {
        let elapsed = start.elapsed().as_nanos();
        let index = self.regions.partition_point(|region| region.end <= offset);
        let region = self
            .regions
            .get(index)
            .filter(|region| region.start <= offset);
        let label = region.map_or("unclassified", |region| region.label.as_str());
        if let Some(labels) = self.calls.get(&offset) {
            for name in labels {
                self.by_label.entry(name.clone()).or_default().entries += 1;
            }
        }
        let sample = self.by_label.entry(label.to_owned()).or_default();
        sample.pointer_steps += pointer_steps;
        sample.dispatches += 1;
        sample.source_steps += source_steps;
        sample.nanoseconds += elapsed;
        if sample.touched.len() <= high {
            sample.touched.resize(high + 1, false);
        }
        sample.touched[low..=high].fill(true);
    }
}
