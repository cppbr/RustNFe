/*
Copyright 2022 João Elson
jetmorju@gmail.com

Web-site: https://cppbrasil.com.br

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
*/

use std::{mem, ops::Index, slice};

/// Mantém um rascunho e os itens que já foram confirmados.
#[derive(Debug, Clone, Default)]
pub struct Container<T> {
    /// Preencha o rascunho e chame `add()` para confirmá-lo.
    pub obj: T,
    items: Vec<T>,
}

impl<T: Default> Container<T> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Move o rascunho para a lista e inicia um novo com `T::default()`.
    pub fn add(&mut self) {
        self.items.push(mem::take(&mut self.obj));
    }

    /// Reinicia o rascunho e esvazia a lista de itens confirmados.
    pub fn clear(&mut self) {
        self.obj = T::default();
        self.items.clear();
    }
}

impl<T> Container<T> {
    /// Confirma um item pronto, preservando o rascunho atual.
    pub fn add_item(&mut self, item: T) {
        self.items.push(item);
    }

    pub fn count(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn value(&self, index: usize) -> Option<&T> {
        self.items.get(index)
    }

    pub fn value_mut(&mut self, index: usize) -> Option<&mut T> {
        self.items.get_mut(index)
    }

    pub fn iter(&self) -> slice::Iter<'_, T> {
        self.items.iter()
    }
}

impl<'a, T> IntoIterator for &'a Container<T> {
    type Item = &'a T;
    type IntoIter = slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a, T> IntoIterator for &'a mut Container<T> {
    type Item = &'a mut T;
    type IntoIter = slice::IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.iter_mut()
    }
}

/// Acesso direto por posição. Assim como em `Vec`, um índice inexistente causa pânico.
impl<T> Index<usize> for Container<T> {
    type Output = T;

    fn index(&self, index: usize) -> &T {
        &self.items[index]
    }
}
