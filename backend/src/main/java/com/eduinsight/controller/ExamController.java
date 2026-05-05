package com.eduinsight.controller;

import com.eduinsight.common.ApiResponse;
import com.eduinsight.dto.ExamRequest;
import com.eduinsight.entity.Exam;
import com.eduinsight.service.ExamService;
import jakarta.validation.Valid;
import lombok.RequiredArgsConstructor;
import org.springframework.web.bind.annotation.DeleteMapping;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PathVariable;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.PutMapping;
import org.springframework.web.bind.annotation.RequestBody;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

import java.util.List;

@RestController
@RequestMapping("/api/exams")
@RequiredArgsConstructor
public class ExamController {
    private final ExamService examService;

    @GetMapping
    public ApiResponse<List<Exam>> list() {
        return ApiResponse.ok(examService.list());
    }

    @GetMapping("/{id}")
    public ApiResponse<Exam> get(@PathVariable Long id) {
        return ApiResponse.ok(examService.get(id));
    }

    @PostMapping
    public ApiResponse<Exam> create(@Valid @RequestBody ExamRequest request) {
        return ApiResponse.ok(examService.create(request));
    }

    @PutMapping("/{id}")
    public ApiResponse<Exam> update(@PathVariable Long id, @Valid @RequestBody ExamRequest request) {
        return ApiResponse.ok(examService.update(id, request));
    }

    @DeleteMapping("/{id}")
    public ApiResponse<Void> delete(@PathVariable Long id) {
        examService.delete(id);
        return ApiResponse.ok(null);
    }
}
