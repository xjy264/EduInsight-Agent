package com.eduinsight.service;

import com.eduinsight.dto.StudentRequest;
import com.eduinsight.entity.Student;
import com.eduinsight.mapper.StudentMapper;
import lombok.RequiredArgsConstructor;
import org.springframework.stereotype.Service;

import java.util.List;

@Service
@RequiredArgsConstructor
public class StudentService {
    private final StudentMapper studentMapper;

    public List<Student> list() {
        return studentMapper.selectList(null);
    }

    public Student get(Long id) {
        Student student = studentMapper.selectById(id);
        if (student == null) {
            throw new IllegalArgumentException("学生不存在");
        }
        return student;
    }

    public Student create(StudentRequest request) {
        Student student = new Student();
        apply(student, request);
        studentMapper.insert(student);
        return student;
    }

    public Student update(Long id, StudentRequest request) {
        Student student = get(id);
        apply(student, request);
        studentMapper.updateById(student);
        return get(id);
    }

    public void delete(Long id) {
        studentMapper.deleteById(id);
    }

    private void apply(Student student, StudentRequest request) {
        student.setName(request.getName());
        student.setStudentNo(request.getStudentNo());
        student.setGrade(request.getGrade());
        student.setClassName(request.getClassName());
        student.setGender(request.getGender());
        student.setRemark(request.getRemark());
    }
}
